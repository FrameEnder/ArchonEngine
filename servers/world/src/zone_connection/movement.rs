//! What the player tells the server of how they're getting about, and what retail's answered: getting off a mount,
//! flight, swimming, a fashion accessory put away, the group pose camera. (Bob's and Connor's Chronofoil captures: each
//! ClientTrigger's answers, every use.)

use kawari::{
    common::{CharacterMode, MoveAnimationType, ObjectId},
    ipc::zone::{ActorControlCategory, ClientTrigger, ClientTriggerCommand, Condition, Conditions},
};

use crate::{ToServer, ZoneConnection, server::is_flying};

/// Whether a move ends a flight: the first that isn't one (520 of retail's 541 flights that ended on a move, within
/// 0.1 s of it; the other 21 some 2.3 s after it.)
fn ends_flight(conditions: &Conditions, anim_type: MoveAnimationType) -> bool {
    conditions.has_condition(Condition::InFlight) && !is_flying(anim_type)
}

impl ZoneConnection {
    /// Off the mount: the conditions, the mode and where the player lands. (An ActorControl, not a Self, as retail.)
    async fn come_off_mount(&mut self) {
        // TODO: Move all this to FromServer::ActorDismounted so all of the logic can be consolidated
        self.conditions = Conditions::default();
        self.conditions
            .toggle_condition(Condition::UsingFashionAccessory, self.ornament_shown() != 0);
        self.send_conditions().await;

        // SetMode isn't important, no, but it's included for accuracy.
        self.set_character_mode(CharacterMode::Normal, 0, true)
            .await;

        let (unk1, unk2, unk3) = kawari::common::dismount_landing(
            &self.player_data.volatile.position,
            self.player_data.volatile.rotation as f32,
        );
        let actor_id = self.player_data.character.actor_id;
        self.actor_control(
            actor_id,
            ActorControlCategory::PlayDismountAnimation { unk1, unk2, unk3 },
        )
        .await;
    }

    async fn tell_server_dismounted(&mut self) {
        // TODO: Remove this `let party_id` in an upcoming party refactor, this is temporary
        let party_id = (self.party_id != 0).then_some(self.party_id);
        self.handle
            .send(ToServer::Dismounted(
                self.player_data.character.actor_id,
                party_id,
            ))
            .await;
    }

    /// ClientTrigger 101.
    pub async fn dismount(&mut self, sequence: u32) {
        self.come_off_mount().await;

        // TODO: This should only be sent when the player is actually riding pillion, but for now, it doesn't seem to hurt sending it unconditionally.
        let actor_id = self.player_data.character.actor_id;
        self.actor_control(
            actor_id,
            ActorControlCategory::RidePillion {
                target_actor_id: ObjectId::default(),
                target_seat_index: 0,
            },
        )
        .await;
        self.actor_control_self(ActorControlCategory::Dismount { sequence })
            .await;
        self.tell_server_dismounted().await;
    }

    /// ClientTrigger 616, the mount off the ground: InFlight, till a move that isn't flying (`moved`.) 626 of 687 were
    /// answered so; the client flies without it, so what the condition does for it isn't known.
    pub async fn start_flying(&mut self) {
        self.conditions.set_condition(Condition::InFlight);
        self.send_conditions().await;
    }

    /// Every move of the player's: a flight's end.
    pub async fn moved(&mut self, anim_type: MoveAnimationType) {
        if ends_flight(&self.conditions, anim_type) {
            self.conditions.remove_condition(Condition::InFlight);
            self.send_conditions().await;
        }
    }

    /// ClientTrigger 608: off the mount if they rode in, the weapon away, and Swimming. The companion goes in till
    /// they're out (`server/companion.rs`.)
    pub async fn begin_swimming(&mut self) {
        if self.player_data.volatile.current_mount != 0 {
            self.come_off_mount().await;
            self.tell_server_dismounted().await;
        }
        let actor_id = self.player_data.character.actor_id;
        self.actor_control(
            actor_id,
            ActorControlCategory::ToggleWeapon {
                shown: false,
                unk_flag: 0,
                unk2: 1,
            },
        )
        .await;
        self.conditions.set_condition(Condition::Swimming);
        self.send_conditions().await;
        self.tell_server(ClientTriggerCommand::BeginSwimming).await;
    }

    /// ClientTrigger 609.
    pub async fn end_swimming(&mut self) {
        self.conditions.remove_condition(Condition::Swimming);
        self.send_conditions().await;
        self.tell_server(ClientTriggerCommand::EndSwimming).await;
    }

    /// A fashion accessory came out (`action::ornament_arrives`): the condition, ahead of its ActorControl.
    pub async fn ornament_out(&mut self, id: u16) {
        self.ornament = id;
        self.conditions
            .set_condition(Condition::UsingFashionAccessory);
        self.send_conditions().await;
    }

    /// The accessory they're seen with. It stays out from zone to zone, but isn't shown in a duty (retail's condition was
    /// off in both duties and on again after each, no ActorControl in between: capture 1aac5be2.)
    pub fn ornament_shown(&self) -> u16 {
        if self.content_finder_condition_id != 0 {
            0
        } else {
            self.ornament
        }
    }

    /// ClientTriggers 109 and 110: the fashion accessory put away. The server tells everyone around, and new ones no
    /// longer see it.
    pub async fn put_away_ornament(&mut self, trigger: ClientTriggerCommand) {
        self.ornament = 0;
        self.conditions
            .remove_condition(Condition::UsingFashionAccessory);
        self.send_conditions().await;
        self.tell_server(trigger).await;
    }

    /// ClientTrigger 314: the group pose or idle camera on or off, which is an online status (18.)
    pub async fn set_camera_mode(&mut self, on: bool) {
        self.camera_mode = on;
        self.update_online_status().await;
    }

    /// ClientTrigger 2300: retail's answer, that number back (22 of 22, custom delivery clients.)
    pub async fn answer_delivery_client(&mut self, npc: u32) {
        self.actor_control_self(ActorControlCategory::DeliveryClientAnswer { npc })
            .await;
    }

    async fn tell_server(&mut self, trigger: ClientTriggerCommand) {
        self.handle
            .send(ToServer::ClientTrigger(
                self.id,
                self.player_data.character.actor_id,
                ClientTrigger {
                    trigger,
                    ..Default::default()
                },
            ))
            .await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Retail's (Chronofoil captures): InFlight is byte 5's 0x80, Swimming byte 6's 0x04, and a flight ends with the
    /// first move without the flying bit.
    #[test]
    fn a_flight_ends_on_the_ground() {
        let mut conditions = Conditions::default();
        assert!(!ends_flight(&conditions, MoveAnimationType::empty()));
        conditions.set_condition(Condition::InFlight);
        assert!(!ends_flight(&conditions, MoveAnimationType::UNKNOWN));
        assert!(!ends_flight(
            &conditions,
            MoveAnimationType::UNKNOWN | MoveAnimationType::STRAFING
        ));
        assert!(ends_flight(&conditions, MoveAnimationType::empty()));
        assert!(ends_flight(&conditions, MoveAnimationType::STRAFING));
    }
}
