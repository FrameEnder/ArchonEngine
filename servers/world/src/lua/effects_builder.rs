use mlua::{FromLua, Lua, UserData, UserDataMethods, Value};

use kawari::ipc::zone::{DamageElement, DamageKind, DamageType, TargetEffect, TargetEffectKind};

use crate::server::BeastOrder;

/// What a periodic (over-time) effect does every tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeriodicKind {
    /// Damage over time, applied to whoever has the status effect.
    Damage,
    /// Healing over time, applied to whoever has the status effect.
    Heal,
    /// MP restored over time, applied to whoever has the status effect.
    RestoreMp,
    /// A job gauge counter that grows while the status lasts, in combat only (Meditate's Kenki.)
    Gauge(GaugeField),
}

/// A periodic effect requested by an action script. The amount is calculated by the script when the action is used.
#[derive(Clone, Copy, Debug)]
pub struct PeriodicSpec {
    /// The status effect that drives this periodic effect. Ticks stop once it's gone.
    pub effect_id: u16,
    pub kind: PeriodicKind,
    /// The amount applied every tick.
    pub amount: u32,
    /// If true, this is applied to the caster instead of the action's targets.
    pub on_self: bool,
}

/// Aetherflow stacks Energy Drain fills (Arcanist/Summoner.)
pub const MAX_AETHERFLOW: u8 = 2;

/// Changes to a job gauge requested by an action script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GaugeOp {
    /// Spend one Lily (White Mage), which also nourishes the Blood Lily if the trait is unlocked.
    SpendLily,
    /// Spend the fully bloomed Blood Lily (White Mage.)
    SpendBloodLily,
    /// Fill Aetherflow to this many stacks (Arcanist/Summoner: Energy Drain, two; Scholar: Aetherflow, three.)
    GainAetherflow(u8),
    /// Spend one Aetherflow stack (Arcanist/Summoner: Fester, Painflare.)
    SpendAetherflow,
    /// Add to (or take from) one of the job gauges' counters, within its range (`GaugeField::range`.)
    Add(GaugeField, i16),
    /// Set one of them.
    Set(GaugeField, i16),
}

/// The job gauges' counters scripts change by name (`effects:gauge_add("beast", 10)`, `player:gauge("beast")`); the
/// client's gauges are FFXIVClientStructs' (`server/job_gauge.rs` packs them.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GaugeField {
    /// Warrior's Beast Gauge.
    Beast,
    /// Monk's chakra (up to ten under Brotherhood).
    Chakra,
    /// Black Mage's Astral Fire (1 to 3) or Umbral Ice (-1 to -3); 0 for neither.
    Element,
    /// Black Mage's Umbral Hearts.
    UmbralHearts,
    /// Black Mage's Polyglot.
    Polyglot,
    /// Black Mage's Paradox (ready).
    Paradox,
    /// Black Mage's Astral Soul.
    AstralSoul,
    /// Black Mage: tenths of a second towards the next Polyglot (`JobGauge::tick`).
    EnochianTimer,
    /// Paladin's Oath Gauge.
    Oath,
    /// Monk's Opo-opo's Fury.
    OpoFury,
    /// Monk's Raptor's Fury.
    RaptorFury,
    /// Monk's Coeurl's Fury.
    CoeurlFury,
    /// Monk's three Beast Chakra, one in each two bits (1 Opo-opo, 2 Raptor, 3 Coeurl), first in the lowest.
    BeastChakra,
    /// Monk's Nadi (1 Lunar, 2 Solar).
    Nadi,
    /// Dragoon: tenths of a second of Life of the Dragon left.
    LifeOfTheDragon,
    /// Dragoon's Firstminds' Focus.
    FirstmindsFocus,
    /// Bard's Repertoire.
    Repertoire,
    /// Bard's Soul Voice.
    SoulVoice,
    /// Bard's Codas (1 Mage's, 2 Army's, 4 Wanderer's).
    Coda,
    /// Ninja's Ninki.
    Ninki,
    /// Ninja's Kazematoi.
    Kazematoi,
    /// Ninja's mudras so far, one in each two bits (1 Ten, 2 Chi, 3 Jin), first in the lowest.
    Mudras,
    /// Summoner's attunement stacks.
    Attunement,
    /// Summoner's attunement (1 Ruby / fire, 2 Topaz / earth, 3 Emerald / wind).
    AttunementType,
    /// Summoner's arcana left (1 Ruby, 2 Topaz, 4 Emerald).
    Arcana,
    /// Scholar's Faerie Gauge.
    Fairy,
    /// Dark Knight's Blood Gauge.
    Blood,
    /// Dark Knight: tenths of a second of Darkside left (`JobGauge::tick`).
    Darkside,
    /// Dark Knight's Dark Arts (The Blackest Night's barrier used up).
    DarkArts,
    /// Gunbreaker's Cartridges.
    Cartridges,
    /// Machinist's Heat Gauge.
    Heat,
    /// Machinist's Battery Gauge.
    Battery,
    /// Dancer's Fourfold Feathers.
    Feathers,
    /// Dancer's Esprit Gauge.
    Esprit,
    /// Dancer's steps to dance, three bits each (1 Emboite, 2 Entrechat, 3 Jete, 4 Pirouette), first in the lowest.
    DanceSteps,
    /// Dancer: how many of them are danced.
    StepIndex,
    /// Samurai's Kenki.
    Kenki,
    /// Samurai's Sen (1 Setsu, 2 Getsu, 4 Ka).
    Sen,
    /// Samurai's Meditation stacks.
    Meditation,
    /// Samurai: the Iaijutsu Tsubame-gaeshi would repeat (2 Goken, 3 Setsugekka, 4 Namikiri).
    Kaeshi,
    /// Reaper's Soul Gauge.
    Soul,
    /// Reaper's Shroud Gauge.
    Shroud,
    /// Reaper's Lemure Shroud.
    Lemure,
    /// Reaper's Void Shroud.
    Void,
    /// Viper's Serpent Offerings.
    Offerings,
    /// Viper's Rattling Coils.
    Coils,
    /// Viper's Anguine Tribute.
    Tribute,
    /// Red Mage's White Mana.
    WhiteMana,
    /// Red Mage's Black Mana.
    BlackMana,
    /// Red Mage's Mana Stacks.
    ManaStacks,
    /// Pictomancer's Palette Gauge.
    Palette,
    /// Pictomancer's White Paint.
    WhitePaint,
    /// Pictomancer's motifs painted (1 Pom, 2 Wing, 4 Claw, 8 Maw, 16 weapon, 32 landscape).
    Canvas,
    /// Pictomancer's depictions (1 Pom, 2 Wings, 4 Claw) and portraits (16 Moogle, 32 Madeen).
    Creature,
    /// Astrologian's three drawn cards, four bits each (1 Balance, 2 Bole, 3 Arrow, 4 Spear, 5 Ewer, 6 Spire).
    AstCards,
    /// Astrologian's minor arcanum (7 Lord, 8 Lady of Crowns).
    AstArcana,
    /// Astrologian: the next draw (0 Astral, 1 Umbral).
    AstDraw,
    /// Sage's Addersgall.
    Addersgall,
    /// Sage: tenths of a second towards the next Addersgall (`JobGauge::tick`).
    AddersgallTimer,
    /// Sage's Addersting.
    Addersting,
    /// Sage's Eukrasia.
    Eukrasia,
    /// Dark Knight: the simulacrum's attacks still to come (no pets: they come with the Dark Knight's own; not shown.)
    ShadowHits,
    /// A pet's attacks still to come (the Machinist's turret or queen: no pets, so they come with the Machinist's
    /// weaponskills; not shown.)
    PetHits,
    /// Each one's potency.
    PetPotency,
    /// Beastmaster's TP.
    Tp,
    /// Beastmaster's Familiar TP: one for all three beasts.
    FamiliarTp,
    /// What the last Trick spent of it.
    FamiliarTpUsed,
    /// Beastmaster: the Battlehorn of the familiar that's out, from 1.
    Battlehorn,
    /// Beastmaster's Inner Compass (`server/instinct.rs`): the affinity held, 7 while a combo is made.
    Instinct,
    /// Beastmaster's affinity held (1 Volant to 4 Eldritch, 5 Sunstrider, 6 Moonstalker).
    Affinity,
    /// Beastmaster's combos in a row.
    InstinctChain,
    /// Beastmaster's kinship borrowed: its kin in the high four bits, its horn in the low.
    Kinship,
    /// Beastmaster's Natural Instinct.
    NaturalInstinct,
    /// Beastmaster's Mastered Instinct.
    MasteredInstinct,
    /// Beastmaster: the potency of the combo on its way (not shown.)
    ComboPotency,
}

impl GaugeField {
    pub const ALL: [GaugeField; 75] = [
        GaugeField::Beast,
        GaugeField::Chakra,
        GaugeField::Element,
        GaugeField::UmbralHearts,
        GaugeField::Polyglot,
        GaugeField::Paradox,
        GaugeField::AstralSoul,
        GaugeField::EnochianTimer,
        GaugeField::Oath,
        GaugeField::OpoFury,
        GaugeField::RaptorFury,
        GaugeField::CoeurlFury,
        GaugeField::BeastChakra,
        GaugeField::Nadi,
        GaugeField::LifeOfTheDragon,
        GaugeField::FirstmindsFocus,
        GaugeField::Repertoire,
        GaugeField::SoulVoice,
        GaugeField::Coda,
        GaugeField::Ninki,
        GaugeField::Kazematoi,
        GaugeField::Mudras,
        GaugeField::Attunement,
        GaugeField::AttunementType,
        GaugeField::Arcana,
        GaugeField::Fairy,
        GaugeField::Blood,
        GaugeField::Darkside,
        GaugeField::DarkArts,
        GaugeField::Cartridges,
        GaugeField::Heat,
        GaugeField::Battery,
        GaugeField::Feathers,
        GaugeField::Esprit,
        GaugeField::DanceSteps,
        GaugeField::StepIndex,
        GaugeField::Kenki,
        GaugeField::Sen,
        GaugeField::Meditation,
        GaugeField::Kaeshi,
        GaugeField::Soul,
        GaugeField::Shroud,
        GaugeField::Lemure,
        GaugeField::Void,
        GaugeField::Offerings,
        GaugeField::Coils,
        GaugeField::Tribute,
        GaugeField::WhiteMana,
        GaugeField::BlackMana,
        GaugeField::ManaStacks,
        GaugeField::Palette,
        GaugeField::WhitePaint,
        GaugeField::Canvas,
        GaugeField::Creature,
        GaugeField::AstCards,
        GaugeField::AstArcana,
        GaugeField::AstDraw,
        GaugeField::Addersgall,
        GaugeField::AddersgallTimer,
        GaugeField::Addersting,
        GaugeField::Eukrasia,
        GaugeField::ShadowHits,
        GaugeField::PetHits,
        GaugeField::PetPotency,
        GaugeField::Tp,
        GaugeField::FamiliarTp,
        GaugeField::FamiliarTpUsed,
        GaugeField::Battlehorn,
        GaugeField::Instinct,
        GaugeField::Affinity,
        GaugeField::InstinctChain,
        GaugeField::Kinship,
        GaugeField::NaturalInstinct,
        GaugeField::MasteredInstinct,
        GaugeField::ComboPotency,
    ];

    pub fn name(self) -> &'static str {
        match self {
            GaugeField::Beast => "beast",
            GaugeField::Chakra => "chakra",
            GaugeField::Element => "element",
            GaugeField::UmbralHearts => "umbral_hearts",
            GaugeField::Polyglot => "polyglot",
            GaugeField::Paradox => "paradox",
            GaugeField::AstralSoul => "astral_soul",
            GaugeField::EnochianTimer => "enochian_timer",
            GaugeField::Oath => "oath",
            GaugeField::OpoFury => "opo_fury",
            GaugeField::RaptorFury => "raptor_fury",
            GaugeField::CoeurlFury => "coeurl_fury",
            GaugeField::BeastChakra => "beast_chakra",
            GaugeField::Nadi => "nadi",
            GaugeField::LifeOfTheDragon => "lotd",
            GaugeField::FirstmindsFocus => "firstminds_focus",
            GaugeField::Repertoire => "repertoire",
            GaugeField::SoulVoice => "soul_voice",
            GaugeField::Coda => "coda",
            GaugeField::Ninki => "ninki",
            GaugeField::Kazematoi => "kazematoi",
            GaugeField::Mudras => "mudras",
            GaugeField::Attunement => "attunement",
            GaugeField::AttunementType => "attunement_type",
            GaugeField::Arcana => "arcana",
            GaugeField::Fairy => "fairy",
            GaugeField::Blood => "blood",
            GaugeField::Darkside => "darkside",
            GaugeField::DarkArts => "dark_arts",
            GaugeField::Cartridges => "cartridges",
            GaugeField::Heat => "heat",
            GaugeField::Battery => "battery",
            GaugeField::Feathers => "feathers",
            GaugeField::Esprit => "esprit",
            GaugeField::DanceSteps => "dance_steps",
            GaugeField::StepIndex => "step_index",
            GaugeField::Kenki => "kenki",
            GaugeField::Sen => "sen",
            GaugeField::Meditation => "meditation",
            GaugeField::Kaeshi => "kaeshi",
            GaugeField::Soul => "soul",
            GaugeField::Shroud => "shroud",
            GaugeField::Lemure => "lemure",
            GaugeField::Void => "void",
            GaugeField::Offerings => "offerings",
            GaugeField::Coils => "coils",
            GaugeField::Tribute => "tribute",
            GaugeField::WhiteMana => "white_mana",
            GaugeField::BlackMana => "black_mana",
            GaugeField::ManaStacks => "mana_stacks",
            GaugeField::Palette => "palette",
            GaugeField::WhitePaint => "white_paint",
            GaugeField::Canvas => "canvas",
            GaugeField::Creature => "creature",
            GaugeField::AstCards => "ast_cards",
            GaugeField::AstArcana => "ast_arcana",
            GaugeField::AstDraw => "ast_draw",
            GaugeField::Addersgall => "addersgall",
            GaugeField::AddersgallTimer => "addersgall_timer",
            GaugeField::Addersting => "addersting",
            GaugeField::Eukrasia => "eukrasia",
            GaugeField::ShadowHits => "shadow_hits",
            GaugeField::PetHits => "pet_hits",
            GaugeField::PetPotency => "pet_potency",
            GaugeField::Tp => "tp",
            GaugeField::FamiliarTp => "familiar_tp",
            GaugeField::FamiliarTpUsed => "familiar_tp_used",
            GaugeField::Battlehorn => "battlehorn",
            GaugeField::Instinct => "instinct",
            GaugeField::Affinity => "affinity",
            GaugeField::InstinctChain => "instinct_chain",
            GaugeField::Kinship => "kinship",
            GaugeField::NaturalInstinct => "natural_instinct",
            GaugeField::MasteredInstinct => "mastered_instinct",
            GaugeField::ComboPotency => "combo_potency",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|field| field.name() == name)
    }

    /// Its place among `ALL`.
    pub fn index(self) -> usize {
        self as usize
    }

    /// The values it can take.
    pub fn range(self) -> (i16, i16) {
        match self {
            GaugeField::Beast => (0, 100),
            GaugeField::Chakra => (0, 10),
            GaugeField::Element => (-3, 3),
            GaugeField::UmbralHearts => (0, 3),
            GaugeField::Polyglot => (0, 3),
            GaugeField::Paradox => (0, 1),
            GaugeField::AstralSoul => (0, 6),
            GaugeField::EnochianTimer => (0, 300),
            GaugeField::Oath => (0, 100),
            GaugeField::OpoFury => (0, 1),
            GaugeField::RaptorFury => (0, 1),
            GaugeField::CoeurlFury => (0, 2),
            GaugeField::BeastChakra => (0, 63),
            GaugeField::Nadi => (0, 3),
            GaugeField::LifeOfTheDragon => (0, 300),
            GaugeField::FirstmindsFocus => (0, 2),
            GaugeField::Repertoire => (0, 4),
            GaugeField::SoulVoice => (0, 100),
            GaugeField::Coda => (0, 7),
            GaugeField::Ninki => (0, 100),
            GaugeField::Kazematoi => (0, 5),
            GaugeField::Mudras => (0, 63),
            GaugeField::Attunement => (0, 4),
            GaugeField::AttunementType => (0, 3),
            GaugeField::Arcana => (0, 7),
            GaugeField::Fairy => (0, 100),
            GaugeField::Blood => (0, 100),
            GaugeField::Darkside => (0, 600),
            GaugeField::DarkArts => (0, 1),
            GaugeField::Cartridges => (0, 6),
            GaugeField::Heat => (0, 100),
            GaugeField::Battery => (0, 100),
            GaugeField::Feathers => (0, 4),
            GaugeField::Esprit => (0, 100),
            GaugeField::DanceSteps => (0, 4095),
            GaugeField::StepIndex => (0, 4),
            GaugeField::Kenki => (0, 100),
            GaugeField::Sen => (0, 7),
            GaugeField::Meditation => (0, 3),
            GaugeField::Kaeshi => (0, 4),
            GaugeField::Soul => (0, 100),
            GaugeField::Shroud => (0, 100),
            GaugeField::Lemure => (0, 5),
            GaugeField::Void => (0, 5),
            GaugeField::Offerings => (0, 100),
            GaugeField::Coils => (0, 3),
            GaugeField::Tribute => (0, 5),
            GaugeField::WhiteMana => (0, 100),
            GaugeField::BlackMana => (0, 100),
            GaugeField::ManaStacks => (0, 3),
            GaugeField::Palette => (0, 100),
            GaugeField::WhitePaint => (0, 5),
            GaugeField::Canvas => (0, 63),
            GaugeField::Creature => (0, 63),
            GaugeField::AstCards => (0, 4095),
            GaugeField::AstArcana => (0, 8),
            GaugeField::AstDraw => (0, 1),
            GaugeField::Addersgall => (0, 3),
            GaugeField::AddersgallTimer => (0, 200),
            GaugeField::Addersting => (0, 3),
            GaugeField::Eukrasia => (0, 1),
            GaugeField::ShadowHits => (0, 6),
            GaugeField::PetHits => (0, 10),
            GaugeField::PetPotency => (0, 2000),
            GaugeField::Tp => (0, 250),
            GaugeField::FamiliarTp => (0, 250),
            GaugeField::FamiliarTpUsed => (0, 250),
            GaugeField::Battlehorn => (0, 3),
            GaugeField::Instinct => (0, 7),
            GaugeField::Affinity => (0, 6),
            GaugeField::InstinctChain => (0, 99),
            GaugeField::Kinship => (0, 255),
            GaugeField::NaturalInstinct => (0, 3),
            GaugeField::MasteredInstinct => (0, 3),
            GaugeField::ComboPotency => (0, 30000),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct EffectsBuilder {
    pub effects: Vec<TargetEffect>,
    /// Over-time effects to start after the action resolves.
    pub periodic: Vec<PeriodicSpec>,
    /// Barriers it gives, with the status holding each (`barrier`, `barrier_self`, `barrier_percent`,
    /// `barrier_percent_self`; `server/barrier.rs`.)
    pub barriers: Vec<BarrierSpec>,
    /// If Some, replaces the MP cost from the Action sheet.
    pub mp_cost_override: Option<u16>,
    /// MP restored to the caster after the action resolves.
    pub restore_mp: u32,
    /// GP given back, to a Disciple of the Land.
    pub restore_gp: u32,
    /// Status effects removed from the caster after the action resolves.
    pub consumed_effects: Vec<u16>,
    /// Status effects on the caster that lose a single stack after the action resolves.
    pub consumed_stacks: Vec<u16>,
    /// Job gauge changes to apply to the caster.
    pub gauge_ops: Vec<GaugeOp>,
    /// For area-of-effect damage, how much less damage (in percent) every target after the first takes.
    pub aoe_falloff_percent: u8,
    /// Its damage is surely critical, or a direct hit (Life Surge, Inner Release's Fell Cleave, Bootshine in Opo-opo
    /// form...): `guarantee_critical`, `guarantee_direct_hit`.
    pub critical_guaranteed: bool,
    pub direct_hit_guaranteed: bool,
    /// If true, heals restore the target to full HP regardless of their amount (e.g. Benediction.)
    pub heal_to_full: bool,
    /// If true, the caster goes to the top of the target's enmity (Provoke.)
    pub provoke: bool,
    /// If true, the target's first status that can be removed is (Esuna.)
    pub cleanse: bool,
    /// If true, a gaze: it lands only on those facing the caster (within 90 degrees of where they look); anyone looking
    /// away is missed. Retail's Akoman's 513 in quest battle 17 (Bob's Chronofoil capture df6f5af9: every target facing
    /// it within 58 degrees paralysed, every one turned 94 degrees or more away missed.)
    pub gaze: bool,
    /// If set, whoever has this status as the action lands evades it: nothing of it lands on them (no damage, no
    /// status), they stay in its result with only the action's own effect, and the director hears `onActionEvaded`.
    /// The Path Infernal's duty (InstanceContent 5066): the player's Dodge (33997) puts status 3709 on them, and each
    /// of the enemy's attacks that came while it was on did nothing to them (retail's target entry was `[27, action,
    /// 0x80]` alone, fourteen times of fourteen in Bob's Chronofoil capture d9454551) and was followed by ActorControl
    /// 1543 from the player.
    pub evaded_with: Option<u16>,
    /// If true, the director hears `onActionLanded` for this action though its caster has no layout ID (a boss's
    /// helper: BNpcBase 9020, layout 0), with the caster's actor ID as the callback's fifth argument.
    pub heard: bool,
    /// If set, each player it lands on is walked towards the caster, whatever they do (`ForcedMoveTowards`), and drawn
    /// in a pose (ActorControl 82 with its value, retail's unknown), for a while: what a Seduced status does. Lady
    /// Amandine's Beguiling Mist (28643) in Haukke Manor (Bob's Chronofoil captures: speed 4, pose 1132, 3.0 s.)
    pub walk_to_caster: Option<WalkToCaster>,
    /// If true, an NPC's action lands on the whole party (the players and the NPCs in it: party bots, Duty Support
    /// members) wherever they are, with these effects each, and on nobody else: shown aimed at the NPC itself, each
    /// member a target. Retail's Porta Decumana helpers' 28511 and 28542 (an AoeEffect8 at the helper naming the
    /// player and the three Duty Support members, each with ExecuteCombo for the action: every one of them in Bob's
    /// 9ba7d981 and 6320ae56) (`on_party`.)
    pub on_party: bool,
    /// Its area takes everyone inside it, the caster's own side too: a gunship's 3482 in the Keeper of the Lake, 1458 to
    /// 1600 off the enemies it came down on (18 hits) as off the party (Bob's Chronofoil capture a65853e2)
    /// (`on_both_sides`.)
    pub on_both_sides: bool,
    /// (status given, status borne): the action doesn't give the first to a target bearing the second
    /// (`spare_bearers`). The Ultimate Weapon's last battle's boss's 29340 and 29341 gave the player status 3122 every
    /// time before the ally's 3123 was on them and never after (Bob's Chronofoil captures 9ba7d981, 6320ae56 and
    /// 50e72631: 3 of 3 before, 0 of 4 after, in each.)
    pub spared: Vec<(u16, u16)>,
    /// The action is for someone at 0 HP: its effects land on them (`for_the_fallen`), where anything but a raise's
    /// offer is otherwise dropped (`action::keep_for_the_dead`). The Ultimate Weapon's last battle's ally's 29344
    /// gives the fallen player status 3123, 13.5 s before they get up.
    pub for_the_fallen: bool,
    /// What a Beastmaster's action asks of their beasts (`server/familiar.rs`), once its results are out.
    pub beasts: Vec<BeastOrder>,
    /// What a familiar's action does for its master and their party, besides what it does to whom it lands on: statuses
    /// (the status, its strength in percent, how long) on each within the action's reach (`party_effect`), and one
    /// detrimental status off each (`party_cleanse`.)
    pub party_statuses: Vec<(u16, i8, f32)>,
    pub party_cleanse: bool,
    /// How much of its damage heals the familiar's master, in percent (`master_absorbs`.)
    pub master_absorbs: u8,
    /// It leaves its target 1 HP (Capture: "target cannot be incapacitated by this attack".)
    pub spares_life: bool,
    /// An area that hurts no one but is for the enemies in it all the same (the lamb's Lullaby): `on_enemies`.
    pub on_enemies: bool,
    /// The chance, in percent, that each enemy it lands on that isn't above its user's level is left with a single digit of
    /// HP (`critical_blow`: Karlabos' Tail Screw.)
    pub hp_to_a_digit: u8,
    /// Potency-like damage added on whom it hits that has a status: the status, and the damage (`more_on`.)
    pub more_on: Option<(u16, u32)>,
    /// Takes one beneficial status off each it hits, and what each gives its user's (or their master's) gauge.
    pub strips: Option<(GaugeField, i16)>,
    /// What taking a detrimental status off (`cleanse`) gives: the gauge, and the share of maximum HP it heals, in percent.
    pub on_cleanse: Option<(GaugeField, i16, u8)>,
    /// The chance, in percent, that each enemy it lands on that isn't above its user's level is doomed: 4594 for 5 s, and then
    /// they fall.
    pub doom: u8,
    /// How far it throws each enemy it lands on, away from its user, in yalms; less than nothing to draw them to it.
    pub throws: f32,
}

/// A barrier an action gives (`EffectsBuilder::barriers`.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarrierSpec {
    /// The status holding it.
    pub status: u16,
    pub size: BarrierSize,
    /// On the one using the action, rather than whoever gets its statuses.
    pub on_self: bool,
}

/// How big a barrier is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BarrierSize {
    Hp(u32),
    /// This share of the one who gets it's maximum HP.
    PercentOfMaxHp(u8),
}

/// Players walked towards the one using the action (`EffectsBuilder::walk_to_caster`.)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WalkToCaster {
    /// How long, in seconds.
    pub seconds: f32,
    /// ForcedMoveTowards' speed (retail's 4.)
    pub speed: u8,
    /// ActorControl 82's value on the player meanwhile (retail's 1132), 0 for none.
    pub pose: u32,
}

/// Status: a revive offered (Raise...), which the dead player can accept.
pub const STATUS_REVIVE_OFFER: u16 = 148;

/// The heal effect's flag (in its last parameter) saying it lands on the one using the action, e.g. a drain.
/// TODO: confirm against a retail drain's effect, which Kawari Bestiary 0.2 records.
pub const EFFECT_ON_SOURCE: u8 = 0x80;

impl UserData for EffectsBuilder {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method_mut(
            "damage",
            // (An amount past 65535 goes out as retail's: its high byte and a flag, `damage_fields`. As a u16 it was
            // a Lua error: the Porta Decumana's 29024 and the last battle's 29565, 9999999 each, did nothing, or
            // stopped the tick. Bob's mark of 2026-11-28: "the attack ultima never went off".)
            // `bonus`: how much of the potency is its combo's and its positional's, in percent (`comboBonus`,
            // Global.lua), which the client puts beside the number.
            |_, this, (damage_type, whole, bonus): (DamageType, u32, Option<u8>)| {
                let (amount, unk3, unk4) = kawari::ipc::zone::damage_fields(whole);
                this.effects.push(TargetEffect(TargetEffectKind::Damage {
                    damage_kind: DamageKind::default(),
                    damage_type,
                    damage_element: DamageElement::Unaspected, // Will be filled in later
                    bonus_percent: bonus.unwrap_or(0),
                    unk3,
                    unk4,
                    amount,
                }));
                Ok(())
            },
        );
        methods.add_method_mut(
            "gain_effect",
            // (`unk1` and `unk2`: the effect's first two bytes, where retail's had something: 150 and 100 in The
            // Ultimate Weapon's last battle's ally's 29344.)
            |_, this, (effect_id, param, duration, unk1, unk2): (u16, u16, f32, Option<u8>, Option<u8>)| {
                this.effects
                    .push(TargetEffect(TargetEffectKind::GainEffect {
                        unk1: unk1.unwrap_or(0),
                        unk2: unk2.unwrap_or(0),
                        unk3: 0,
                        effect_id,
                        duration,
                        param,
                    }));
                Ok(())
            },
        );
        // An effect retail sent that Kawari has no name for, as retail sent it: kind 50 or 73, its sixth byte and
        // its value (`TargetEffectKind::Unknown50`, `Unknown73`); or 62 (the Beastmaster's: 355 on what Capture marked, 356 on
        // what Gauge looked at, 357 on whoever sounded a Battlehorn, each with 0x80; Bob's Chronofoil capture 65d51be7.)
        methods.add_method_mut(
            "unknown_effect",
            |_, this, (kind, value, sixth): (u8, u16, Option<u8>)| {
                let unk = [0, 0, 0, 0, sixth.unwrap_or(0)];
                match kind {
                    50 => this
                        .effects
                        .push(TargetEffect(TargetEffectKind::Unknown50 { unk, value })),
                    73 => this
                        .effects
                        .push(TargetEffect(TargetEffectKind::Unknown73 { unk, value })),
                    62 => this.effects.push(TargetEffect(TargetEffectKind::Unknown {
                        magic: 62,
                        param0: 0,
                        param1: 0,
                        param2: 0,
                        param3: 0,
                        param4: sixth.unwrap_or(0),
                        value,
                    })),
                    _ => {
                        return Err(mlua::Error::RuntimeError(format!(
                            "unknown_effect: no effect kind {kind}"
                        )));
                    }
                }
                Ok(())
            },
        );
        // Raise and the like: the dead target is offered a revive (status 148, param 8, 60 s) as retail's effect
        // carries it (Bob's Chronofoil captures: 20 in the second byte.)
        methods.add_method_mut("offer_revive", |_, this, _: ()| {
            this.effects
                .push(TargetEffect(TargetEffectKind::GainEffect {
                    unk1: 0,
                    unk2: 20,
                    unk3: 0,
                    effect_id: STATUS_REVIVE_OFFER,
                    duration: 60.0,
                    param: 8,
                }));
            Ok(())
        });
        methods.add_method_mut(
            "gain_effect_self",
            // `strength`: how strong the status is, in percent and signed (`StatusEffects::strengths`): Fuka's -10.
            |_, this, (effect_id, param, duration, strength): (u16, u16, f32, Option<i8>)| {
                this.effects
                    .push(TargetEffect(TargetEffectKind::GainEffectSelf {
                        unk1: strength.unwrap_or(0) as u8,
                        unk2: 0,
                        // Retail's always has 0x80 here (5,517 of 5,517 in Bob's Chronofoil captures.)
                        unk3: 0x80,
                        effect_id,
                        duration,
                        param,
                    }));
                Ok(())
            },
        );
        // TODO: if we ever decide to redo the effectbuilder to not directly push actioneffects, this should also be redone
        // so we can remove the param arg. Assuming there isn't effects with the same ID but different params?
        methods.add_method_mut(
            "lose_effect",
            // (The status's param is 0 if it isn't given: the Porta Decumana's first boss's 28993 to 28995 named
            // none, and each stopped the world's tick with a Lua error where it should have taken a status off him,
            // 2026-11-28.)
            |_, this, (effect_id, effect_param): (u16, Option<u16>)| {
                this.effects
                    .push(TargetEffect(TargetEffectKind::LoseEffect {
                        param: effect_param.unwrap_or(0),
                        unk: [0; 3],
                        effect_id,
                    }));
                Ok(())
            },
        );
        // A barrier held by `status` (given with `gain_effect` or `gain_effect_self`): of `amount` HP, or of a share of
        // each one's maximum HP, on whoever gets the action's statuses or on the one using it.
        methods.add_method_mut("barrier", |_, this, (status, amount): (u16, u32)| {
            this.barriers.push(BarrierSpec {
                status,
                size: BarrierSize::Hp(amount),
                on_self: false,
            });
            Ok(())
        });
        methods.add_method_mut("barrier_self", |_, this, (status, amount): (u16, u32)| {
            this.barriers.push(BarrierSpec {
                status,
                size: BarrierSize::Hp(amount),
                on_self: true,
            });
            Ok(())
        });
        methods.add_method_mut(
            "barrier_percent",
            |_, this, (status, percent): (u16, u8)| {
                this.barriers.push(BarrierSpec {
                    status,
                    size: BarrierSize::PercentOfMaxHp(percent),
                    on_self: false,
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "barrier_percent_self",
            |_, this, (status, percent): (u16, u8)| {
                this.barriers.push(BarrierSpec {
                    status,
                    size: BarrierSize::PercentOfMaxHp(percent),
                    on_self: true,
                });
                Ok(())
            },
        );
        methods.add_method_mut("heal", |_, this, amount: u16| {
            this.effects.push(TargetEffect(TargetEffectKind::Heal {
                unk1: [0; 5],
                amount,
            }));
            Ok(())
        });
        // Restores HP to whoever used the action, e.g. a drain. Against players an NPC's drain gives back what the
        // action's damage took (see action.rs), so `amount` only matters otherwise.
        methods.add_method_mut("heal_self", |_, this, amount: u16| {
            this.effects.push(TargetEffect(TargetEffectKind::Heal {
                unk1: [0, 0, 0, 0, EFFECT_ON_SOURCE],
                amount,
            }));
            Ok(())
        });
        // Restores all of the target's HP.
        methods.add_method_mut("heal_to_full", |_, this, _: ()| {
            this.heal_to_full = true;
            this.effects.push(TargetEffect(TargetEffectKind::Heal {
                unk1: [0; 5],
                amount: u16::MAX, // Replaced with the real amount later
            }));
            Ok(())
        });
        // It lands on the whole party, wherever they are (see `EffectsBuilder::on_party`.)
        methods.add_method_mut("on_party", |_, this, _: ()| {
            this.on_party = true;
            Ok(())
        });
        // Its area takes the caster's own side too (see `EffectsBuilder::on_both_sides`.)
        methods.add_method_mut("on_both_sides", |_, this, _: ()| {
            this.on_both_sides = true;
            Ok(())
        });
        methods.add_method_mut("for_the_fallen", |_, this, _: ()| {
            this.for_the_fallen = true;
            Ok(())
        });
        // A status this action gives isn't given to a target that bears another (`EffectsBuilder::spared`.)
        methods.add_method_mut("spare_bearers", |_, this, (given, borne): (u16, u16)| {
            this.spared.push((given, borne));
            Ok(())
        });
        // Players it lands on walk towards the caster for `seconds` (see `EffectsBuilder::walk_to_caster`.)
        methods.add_method_mut(
            "walk_to_caster",
            |_, this, (seconds, speed, pose): (f32, u8, Option<u32>)| {
                this.walk_to_caster = Some(WalkToCaster {
                    seconds,
                    speed,
                    pose: pose.unwrap_or_default(),
                });
                Ok(())
            },
        );
        // `effects:evaded_with(status)`: whoever has the status evades the action (see `EffectsBuilder::evaded_with`.)
        methods.add_method_mut("evaded_with", |_, this, status: u16| {
            this.evaded_with = Some(status);
            Ok(())
        });
        // `effects:heard()`: the director hears this action's landing whoever cast it (`EffectsBuilder::heard`.)
        methods.add_method_mut("heard", |_, this, _: ()| {
            this.heard = true;
            Ok(())
        });
        // A gaze: only those facing the caster are affected (see `EffectsBuilder::gaze`.)
        methods.add_method_mut("gaze", |_, this, _: ()| {
            this.gaze = true;
            Ok(())
        });
        // The caster goes to the top of the target's enmity list.
        methods.add_method_mut("provoke", |_, this, _: ()| {
            this.provoke = true;
            Ok(())
        });
        // Removes the target's first status that can be (Status.CanDispel), e.g. Esuna.
        methods.add_method_mut("cleanse", |_, this, _: ()| {
            this.cleanse = true;
            Ok(())
        });
        methods.add_method_mut("interrupt", |_, this, _: ()| {
            this.effects
                .push(TargetEffect(TargetEffectKind::InterruptAction {}));
            Ok(())
        });
        // Knocks the target back by the Knockback sheet's row (the client moves them; see `TargetEffectKind::Knockback`.)
        // Nothing on a miss.
        methods.add_method_mut("knockback", |_, this, knockback_id: u16| {
            this.effects.push(TargetEffect(TargetEffectKind::Knockback {
                unk: [0; 5],
                knockback_id,
            }));
            Ok(())
        });
        // Draws the target to the action's source by the Attract sheet's row (the client moves them; see
        // `TargetEffectKind::Attract`.) Nothing on a miss.
        methods.add_method_mut("attract", |_, this, attract_id: u16| {
            this.effects.push(TargetEffect(TargetEffectKind::Attract {
                unk: [0; 5],
                attract_id,
            }));
            Ok(())
        });
        // Takes the action's source to its target by the Attract sheet's row (`TargetEffectKind::RushToTarget`,
        // `server/rush.rs`.)
        methods.add_method_mut("rush_to_target", |_, this, attract_id: u16| {
            this.effects
                .push(TargetEffect(TargetEffectKind::RushToTarget {
                    unk: [0, 0, 0, 0, EFFECT_ON_SOURCE],
                    attract_id,
                }));
            Ok(())
        });
        // Ties the action's source and its target with the Channeling sheet's row's line
        // (`TargetEffectKind::Channel`.)
        methods.add_method_mut("channel", |_, this, channeling_id: u16| {
            this.effects.push(TargetEffect(TargetEffectKind::Channel {
                unk: [0, 0, 0, 0, EFFECT_ON_SOURCE],
                channeling_id,
            }));
            Ok(())
        });
        methods.add_method_mut("play_vfx", |_, this, effect_id: u16| {
            this.effects.push(TargetEffect(TargetEffectKind::PlayVFX {
                unk: [0; 5],
                effect_id,
            }));
            Ok(())
        });
        // Tosses the target into the air where it stands: the GimmickJump sheet's row and the effect's own value
        // (`action::toss_target`; the Stone Vigil's whirlwinds' 28731: 64 and 173.) Nothing on a miss.
        methods.add_method_mut("toss", |_, this, (gimmick_jump, value): (u8, u16)| {
            let value = value.to_le_bytes();
            this.effects.push(TargetEffect(TargetEffectKind::SummonPet {
                unk: [gimmick_jump, 0, 0, 0, 0, value[0], value[1]],
            }));
            Ok(())
        });
        methods.add_method_mut("summon_pet", |_, this, _: ()| {
            this.effects.push(TargetEffect(TargetEffectKind::SummonPet {
                unk: [0, 0, 0, 0, 128, 157, 0],
            }));
            Ok(())
        });
        methods.add_method_mut("execute_combo", |_, this, sequence: u8| {
            this.effects
                .push(TargetEffect(TargetEffectKind::ExecuteCombo {
                    sequence,
                    unk2: 0,
                    unk3: 0,
                    unk4: 0,
                    unk5: 128,
                    action_id: 0, // The action's, filled in by `execute_action`
                }));
            Ok(())
        });
        // `effects:item_work()`: the effect retail's materia extraction (action 2469) carried, kind 61 with nothing
        // in it (Bob's Chronofoil capture abdc2c14.) The kind is `summon_companion`'s, which has a 1 and summons;
        // this one only shows.
        methods.add_method_mut("item_work", |_, this, _: ()| {
            this.effects.push(TargetEffect(TargetEffectKind::Unknown {
                magic: 61,
                param0: 0,
                param1: 0,
                param2: 0,
                param3: 0,
                param4: 0,
                value: 0,
            }));
            Ok(())
        });
        // `effects:model_state(value)`: kind 56 with that value: retail's Shiva's change of weapon had it after the status
        // (86 with her staff, 84 with her sword, 87 as either melts away; the Akh Afah Amphitheatre (Hard), Bob's
        // Chronofoil capture d47efb6a of 2026-12-24.) What the client does with it isn't known.
        methods.add_method_mut("model_state", |_, this, value: u16| {
            this.effects.push(TargetEffect(TargetEffectKind::Unknown {
                magic: 56,
                param0: 0,
                param1: 0,
                param2: 0,
                param3: 0,
                param4: 0,
                value,
            }));
            Ok(())
        });
        methods.add_method_mut("summon_companion", |_, this, _: ()| {
            this.effects
                .push(TargetEffect(TargetEffectKind::SummonCompanion {
                    param0: 0,
                    param1: 0,
                    param2: 0,
                    param3: 0,
                    param4: 0,
                    value: 1,
                }));
            Ok(())
        });

        // Over-time effects

        // Gives the target(s) a status effect that deals `tick_amount` damage every 3 seconds while it lasts.
        methods.add_method_mut(
            "damage_over_time",
            // (`param` and `unk1`, the status's param and the effect's first byte, where retail's had something: 1 and 94
            // for Snowcloak's Deep Freeze, 3479.)
            |_,
             this,
             (effect_id, duration, tick_amount, param, unk1): (
                u16,
                f32,
                u32,
                Option<u16>,
                Option<u8>,
            )| {
                this.effects
                    .push(TargetEffect(TargetEffectKind::GainEffect {
                        unk1: unk1.unwrap_or(0),
                        unk2: 0,
                        unk3: 0,
                        effect_id,
                        duration,
                        param: param.unwrap_or(0),
                    }));
                this.periodic.push(PeriodicSpec {
                    effect_id,
                    kind: PeriodicKind::Damage,
                    amount: tick_amount,
                    on_self: false,
                });
                Ok(())
            },
        );
        // Gives the target(s) a status effect that heals `tick_amount` every 3 seconds while it lasts.
        methods.add_method_mut(
            "heal_over_time",
            // (`unk1` and `unk2`, the effect's first two bytes, where retail's had something: Shiva's sword's 526.)
            |_,
             this,
             (effect_id, duration, tick_amount, unk1, unk2): (
                u16,
                f32,
                u32,
                Option<u8>,
                Option<u8>,
            )| {
                this.effects
                    .push(TargetEffect(TargetEffectKind::GainEffect {
                        unk1: unk1.unwrap_or(0),
                        unk2: unk2.unwrap_or(0),
                        unk3: 0,
                        effect_id,
                        duration,
                        param: 0,
                    }));
                this.periodic.push(PeriodicSpec {
                    effect_id,
                    kind: PeriodicKind::Heal,
                    amount: tick_amount,
                    on_self: false,
                });
                Ok(())
            },
        );
        // Gives the caster a status effect that heals it `tick_amount` every 3 seconds while it lasts: the Akoman's drain
        // (1127) gave it Regen (158) for 21 s, about 90 a tick (Bob's Chronofoil capture df6f5af9.)
        methods.add_method_mut(
            "heal_over_time_self",
            |_, this, (effect_id, duration, tick_amount): (u16, f32, u32)| {
                this.effects
                    .push(TargetEffect(TargetEffectKind::GainEffectSelf {
                        unk1: 0,
                        unk2: 0,
                        unk3: 0,
                        effect_id,
                        duration,
                        param: 0,
                    }));
                this.periodic.push(PeriodicSpec {
                    effect_id,
                    kind: PeriodicKind::Heal,
                    amount: tick_amount,
                    on_self: true,
                });
                Ok(())
            },
        );
        // Gives the caster a status effect that restores `tick_amount` MP every 3 seconds while it lasts.
        methods.add_method_mut(
            "restore_mp_over_time_self",
            |_, this, (effect_id, duration, tick_amount): (u16, f32, u32)| {
                this.effects
                    .push(TargetEffect(TargetEffectKind::GainEffectSelf {
                        unk1: 0,
                        unk2: 0,
                        unk3: 0,
                        effect_id,
                        duration,
                        param: 0,
                    }));
                this.periodic.push(PeriodicSpec {
                    effect_id,
                    kind: PeriodicKind::RestoreMp,
                    amount: tick_amount,
                    on_self: true,
                });
                Ok(())
            },
        );

        // While the caster has this status (given elsewhere in the script), a job gauge counter grows by `amount` every
        // 3 seconds in combat: `gauge_over_time(1231, "kenki", 10)`.
        methods.add_method_mut(
            "gauge_over_time",
            |_, this, (effect_id, name, amount): (u16, String, u32)| {
                let field = GaugeField::from_name(&name)
                    .ok_or_else(|| mlua::Error::runtime(format!("no job gauge counter {name}")))?;
                this.periodic.push(PeriodicSpec {
                    effect_id,
                    kind: PeriodicKind::Gauge(field),
                    amount,
                    on_self: true,
                });
                Ok(())
            },
        );

        // Resources

        // Restores MP to the caster.
        methods.add_method_mut("restore_mp", |_, this, amount: u32| {
            this.restore_mp = this.restore_mp.saturating_add(amount);
            Ok(())
        });
        // Restores GP to the user, and shows it: retail's effect kind 13 with the amount (Bob's Chronofoil capture
        // 63fcdf06: a high-quality Cordial's `0D 00 00 00 00 00 5E 01`, 350.)
        methods.add_method_mut("restore_gp", |_, this, amount: u16| {
            this.restore_gp = this.restore_gp.saturating_add(amount as u32);
            this.effects.push(TargetEffect(TargetEffectKind::GainGp {
                unk: [0; 5],
                amount,
            }));
            Ok(())
        });
        // Overrides the MP cost from the Action sheet (for example, 0 for a free cast.)
        methods.add_method_mut("set_mp_cost", |_, this, cost: u16| {
            this.mp_cost_override = Some(cost);
            Ok(())
        });
        // Removes a status effect from the caster once the action resolves.
        methods.add_method_mut("consume_effect", |_, this, effect_id: u16| {
            this.consumed_effects.push(effect_id);
            Ok(())
        });
        // Removes one stack of a status effect from the caster once the action resolves. The effect is removed at zero stacks.
        methods.add_method_mut("consume_effect_stack", |_, this, effect_id: u16| {
            this.consumed_stacks.push(effect_id);
            Ok(())
        });

        // Job gauges

        methods.add_method_mut("spend_lily", |_, this, _: ()| {
            this.gauge_ops.push(GaugeOp::SpendLily);
            Ok(())
        });
        methods.add_method_mut("spend_blood_lily", |_, this, _: ()| {
            this.gauge_ops.push(GaugeOp::SpendBloodLily);
            Ok(())
        });
        // Two stacks, or as many as given (`gain_aetherflow(3)` for the Scholar.)
        methods.add_method_mut("gain_aetherflow", |_, this, stacks: Option<u8>| {
            this.gauge_ops
                .push(GaugeOp::GainAetherflow(stacks.unwrap_or(MAX_AETHERFLOW)));
            Ok(())
        });
        methods.add_method_mut("spend_aetherflow", |_, this, _: ()| {
            this.gauge_ops.push(GaugeOp::SpendAetherflow);
            Ok(())
        });
        // Its damage is surely critical / a direct hit.
        methods.add_method_mut("guarantee_critical", |_, this, _: ()| {
            this.critical_guaranteed = true;
            Ok(())
        });
        methods.add_method_mut("guarantee_direct_hit", |_, this, _: ()| {
            this.direct_hit_guaranteed = true;
            Ok(())
        });
        // Changes a job gauge counter by name (`GaugeField`): `gauge_add("beast", -50)`, `gauge_set("element", 3)`.
        methods.add_method_mut("gauge_add", |_, this, (name, amount): (String, i16)| {
            let field = GaugeField::from_name(&name)
                .ok_or_else(|| mlua::Error::runtime(format!("no job gauge counter {name}")))?;
            this.gauge_ops.push(GaugeOp::Add(field, amount));
            Ok(())
        });
        methods.add_method_mut("gauge_set", |_, this, (name, value): (String, i16)| {
            let field = GaugeField::from_name(&name)
                .ok_or_else(|| mlua::Error::runtime(format!("no job gauge counter {name}")))?;
            this.gauge_ops.push(GaugeOp::Set(field, value));
            Ok(())
        });

        // The Beastmaster (`server/familiar.rs`)

        methods.add_method_mut("gauge_beast", |_, this, _: ()| {
            this.beasts.push(BeastOrder::Gauge);
            Ok(())
        });
        methods.add_method_mut("capture", |_, this, _: ()| {
            this.beasts.push(BeastOrder::Capture);
            this.spares_life = true;
            Ok(())
        });
        methods.add_method_mut("battlehorn", |_, this, horn: u8| {
            this.beasts.push(BeastOrder::Battlehorn(horn));
            Ok(())
        });
        // "trick", "release" or "parting_blow".
        methods.add_method_mut("familiar", |_, this, order: String| {
            this.beasts.push(match order.as_str() {
                "trick" => BeastOrder::Trick,
                "release" => BeastOrder::Release,
                "parting_blow" => BeastOrder::PartingBlow,
                _ => return Err(mlua::Error::runtime(format!("no order {order}"))),
            });
            Ok(())
        });
        methods.add_method_mut("borrow", |_, this, _: ()| {
            this.beasts.push(BeastOrder::Borrow);
            Ok(())
        });
        // An instinctual skill of this affinity, for `potency`.
        methods.add_method_mut("instinct", |_, this, (affinity, potency): (u8, u16)| {
            this.beasts.push(BeastOrder::Instinct { affinity, potency });
            Ok(())
        });
        methods.add_method_mut(
            "party_effect",
            |_, this, (status, duration, strength): (u16, f32, Option<i8>)| {
                this.party_statuses
                    .push((status, strength.unwrap_or(0), duration));
                Ok(())
            },
        );
        methods.add_method_mut("party_cleanse", |_, this, _: ()| {
            this.party_cleanse = true;
            Ok(())
        });
        methods.add_method_mut("master_absorbs", |_, this, percent: u8| {
            this.master_absorbs = percent;
            Ok(())
        });
        methods.add_method_mut("on_enemies", |_, this, _: ()| {
            this.on_enemies = true;
            Ok(())
        });
        methods.add_method_mut("hp_to_a_digit", |_, this, percent: u8| {
            this.hp_to_a_digit = percent;
            Ok(())
        });
        methods.add_method_mut("more_on", |_, this, (status, damage): (u16, u32)| {
            this.more_on = Some((status, damage));
            Ok(())
        });
        methods.add_method_mut("strips", |_, this, (name, amount): (String, i16)| {
            this.strips = Some((gauge_field(&name)?, amount));
            Ok(())
        });
        methods.add_method_mut(
            "on_cleanse",
            |_, this, (name, amount, percent): (String, i16, u8)| {
                this.on_cleanse = Some((gauge_field(&name)?, amount, percent));
                Ok(())
            },
        );
        methods.add_method_mut("throws", |_, this, yalms: f32| {
            this.throws = yalms;
            Ok(())
        });
        methods.add_method_mut("doom", |_, this, percent: u8| {
            this.doom = percent;
            Ok(())
        });

        // Area-of-effect

        // Every target after the first takes `percent` less damage.
        methods.add_method_mut("aoe_falloff", |_, this, percent: u8| {
            this.aoe_falloff_percent = percent.min(100);
            Ok(())
        });
    }
}

fn gauge_field(name: &str) -> mlua::Result<GaugeField> {
    GaugeField::from_name(name)
        .ok_or_else(|| mlua::Error::runtime(format!("no job gauge counter {name}")))
}

impl FromLua for EffectsBuilder {
    fn from_lua(value: Value, _: &Lua) -> mlua::Result<Self> {
        match value {
            Value::UserData(ud) => Ok(ud.borrow::<Self>()?.clone()),
            _ => unreachable!(),
        }
    }
}
