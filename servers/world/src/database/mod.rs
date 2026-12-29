mod auracite_extended;
mod character;
mod friends;
mod linkshell;
mod mail;
mod marketboard;
mod retainer;

mod housing;
pub use housing::{WARD_FURNITURE, garden_block};
mod models;

pub use models::{
    AetherCurrent, Aetheryte, Buddy, Character, ClassJob, Companion, Content, Customize, Friends,
    GrandCompany, House, Mentor, Quest, SearchInfo, Unlock, Volatile,
};

mod schema;
mod social;

use diesel::{Connection, QueryDsl, RunQueryDsl, SqliteConnection, prelude::*};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};
use kawari::common::ObjectId;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

pub struct WorldDatabase {
    connection: SqliteConnection,
}

/// Upstream's schema, the first migration: upstream changes it in place (2026-11: `volatile.query` and the house
/// tables), which a database made before the change never sees, Diesel having run `current_world` on it already.
const CURRENT_WORLD: &str = include_str!("../../migrations/current_world/up.sql");

#[derive(QueryableByName)]
struct ColumnName {
    #[diesel(sql_type = diesel::sql_types::Text)]
    name: String,
}

/// The tables `current_world` makes: (name, its CREATE TABLE statement, its columns as (name, definition)).
fn current_world_tables() -> Vec<(String, String, Vec<(String, String)>)> {
    let mut tables = Vec::new();
    for statement in CURRENT_WORLD.split(';') {
        let statement = statement.trim();
        let Some(rest) = statement.strip_prefix("CREATE TABLE `") else {
            continue;
        };
        let Some((name, body)) = rest.split_once("`(") else {
            continue;
        };
        let columns = body
            .lines()
            .filter_map(|line| line.trim().trim_end_matches(',').strip_prefix('`'))
            .filter_map(|line| line.split_once("` "))
            .map(|(column, definition)| (column.to_string(), definition.to_string()))
            .collect();
        tables.push((name.to_string(), statement.to_string(), columns));
    }
    tables
}

/// Brings a database made by an older `current_world` up to the one in this build: the tables it doesn't have are
/// made, and the columns it doesn't have are added, empty (`''` for text, 0 otherwise; what reads them takes that as
/// their default, as `InstanceQuery` does). Diesel's migrations can't do it: SQLite adds no column "if it isn't
/// there", and a new database has them from `current_world` already. Returns what it added, for the log.
pub(crate) fn catch_up_with_current_world(connection: &mut SqliteConnection) -> Vec<String> {
    let mut added = Vec::new();
    for (table, create, columns) in current_world_tables() {
        let existing: Vec<String> =
            diesel::sql_query(format!("SELECT name FROM pragma_table_info('{table}')"))
                .load::<ColumnName>(connection)
                .unwrap_or_default()
                .into_iter()
                .map(|column| column.name)
                .collect();
        if existing.is_empty() {
            match diesel::sql_query(&create).execute(connection) {
                Ok(_) => added.push(table.clone()),
                Err(err) => tracing::error!("Couldn't make upstream's table {table}: {err:?}"),
            }
            continue;
        }
        for (column, definition) in columns {
            if existing.contains(&column) {
                continue;
            }
            if definition.contains("PRIMARY KEY") {
                tracing::error!(
                    "Upstream's {table}.{column} is a key this database's table doesn't have: it can't be added"
                );
                continue;
            }
            let default = if definition.starts_with("TEXT") {
                "''"
            } else {
                "0"
            };
            let statement = format!(
                "ALTER TABLE `{table}` ADD COLUMN `{column}` {definition} DEFAULT {default}"
            );
            match diesel::sql_query(&statement).execute(connection) {
                Ok(_) => added.push(format!("{table}.{column}")),
                Err(err) => tracing::error!("Couldn't add upstream's {table}.{column}: {err:?}"),
            }
        }
    }
    if !added.is_empty() {
        tracing::info!(
            "The database was made before upstream changed its schema: added {}",
            added.join(", ")
        );
    }
    added
}

impl Default for WorldDatabase {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldDatabase {
    pub fn new() -> Self {
        let mut connection =
            SqliteConnection::establish("world.db").expect("Failed to open database!");

        connection.run_pending_migrations(MIGRATIONS).unwrap();
        catch_up_with_current_world(&mut connection);

        Self { connection }
    }

    fn generate_content_id() -> u32 {
        fastrand::u32(..)
    }

    fn generate_actor_id() -> ObjectId {
        ObjectId(fastrand::u32(..))
    }

    /// returns
    pub fn find_service_account(&mut self, for_content_id: u64) -> u64 {
        use schema::character::dsl::*;

        character
            .filter(content_id.eq(for_content_id as i64))
            .select(service_account_id)
            .first::<i64>(&mut self.connection)
            .unwrap_or_default() as u64
    }

    pub fn do_cleanup_tasks(&mut self) {
        // Ensure the most volatile aspects of the db are reset to a clean state.
        // We expect these to be "offline" as the initial state elsewhere for things like the online player count and friend lists to function correctly.
        {
            use schema::volatile::dsl::*;

            diesel::update(volatile)
                .set(is_online.eq(false))
                .execute(&mut self.connection)
                .unwrap();
        }

        // Clean up orphaned linkshells with no members that were missed somehow. This should theoretically not happen without manual database edits.
        {
            use schema::linkshell_members::dsl::*;

            for (orphaned_linkshell_id, _) in self.find_all_linkshells() {
                if let Ok(members) = linkshell_members
                    .select(models::LinkshellMembers::as_select())
                    .filter(linkshell_id.eq(orphaned_linkshell_id as i64))
                    .load(&mut self.connection)
                    && members.is_empty()
                {
                    tracing::info!(
                        "Found orphaned linkshell {orphaned_linkshell_id} with zero members, cleaning it up now."
                    );
                    self.remove_linkshell(orphaned_linkshell_id);
                }
            }

            // TODO: Auto-promote new owners in linkshells that don't have owners, which should theoretically not happen without manual database edits.
        }
    }
}

#[declare_sql_function]
extern "SQL" {
    fn datetime() -> diesel::sql_types::Text;
}

#[declare_sql_function]
extern "SQL" {
    fn unixepoch() -> diesel::sql_types::BigInt;
}

#[cfg(test)]
mod migration_tests {
    use super::*;

    /// A new database gets every migration in order, and an existing one (made before map discovery was saved)
    /// gains the column with nothing discovered.
    #[test]
    fn migrations_apply_in_order() {
        let mut connection = SqliteConnection::establish(":memory:").unwrap();
        connection.run_pending_migrations(MIGRATIONS).unwrap();

        // Only the unlock table matters here, not the character it belongs to.
        diesel::sql_query("PRAGMA foreign_keys = OFF")
            .execute(&mut connection)
            .unwrap();
        diesel::sql_query(
            "INSERT INTO `unlock` (content_id, unlocks, seen_active_help, minions, mounts, orchestrion_rolls, \
             cutscene_seen, ornaments, caught_fish, caught_spearfish, adventures, triple_triad_cards, \
             glasses_styles, chocobo_taxi_stands, titles) VALUES (1, '[]', '[]', '[]', '[]', '[]', '[]', '[]', \
             '[]', '[]', '[]', '[]', '[]', '[]', '[]')",
        )
        .execute(&mut connection)
        .unwrap();
        let unlock: models::Unlock = schema::unlock::table.first(&mut connection).unwrap();
        assert!(unlock.map_discovery.data.is_empty());
        assert!(unlock.beasts.data.is_empty());
        assert!(unlock.secret_recipe_books.data.is_empty() && unlock.framers_kits.data.is_empty());
        assert!(unlock.battlehorns.data.is_empty());
    }

    /// Upstream's merge of 2026-12-01 changed `current_world` in place: `volatile.query` and the five house tables. A
    /// database made before it (Bob's) has neither, and every character's volatile row failed to load without the
    /// column. It catches up as it's opened: a character saved before is in a public instance, and a new database
    /// needs nothing.
    #[test]
    fn a_database_from_before_upstream_s_schema_change_catches_up() {
        let mut connection = SqliteConnection::establish(":memory:").unwrap();
        connection.run_pending_migrations(MIGRATIONS).unwrap();
        assert!(catch_up_with_current_world(&mut connection).is_empty());

        // As it was before: no query, no houses, and a character saved in it.
        diesel::sql_query("PRAGMA foreign_keys = OFF")
            .execute(&mut connection)
            .unwrap();
        for statement in [
            "ALTER TABLE `volatile` DROP COLUMN `query`",
            "DROP TABLE `house_exterior`",
            "DROP TABLE `house_interior`",
            "DROP TABLE `house_ban_list`",
            "DROP TABLE `house_shared_tenants`",
            "DROP TABLE `house`",
        ] {
            diesel::sql_query(statement)
                .execute(&mut connection)
                .unwrap();
        }
        let columns: Vec<String> =
            diesel::sql_query("SELECT name FROM pragma_table_info('volatile')")
                .load::<ColumnName>(&mut connection)
                .unwrap()
                .into_iter()
                .map(|column| format!("`{}`", column.name))
                .collect();
        let values = vec!["0"; columns.len()].join(", ");
        diesel::sql_query(format!(
            "INSERT INTO `volatile` ({}) VALUES ({values})",
            columns.join(", ")
        ))
        .execute(&mut connection)
        .unwrap();

        let mut added = catch_up_with_current_world(&mut connection);
        added.sort();
        assert_eq!(
            added,
            [
                "house",
                "house_ban_list",
                "house_exterior",
                "house_interior",
                "house_shared_tenants",
                "volatile.query",
            ]
        );
        let query: crate::InstanceQuery = schema::volatile::table
            .select(schema::volatile::query)
            .first(&mut connection)
            .unwrap();
        assert_eq!(query, crate::InstanceQuery::Public);
        // And nothing more the next time it's opened.
        assert!(catch_up_with_current_world(&mut connection).is_empty());
    }
}
