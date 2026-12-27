//! All that Minecraft has, by name. The lists are in `names/`, taken from its
//! files.

macro_rules! lists {
    ($($(#[$about:meta])* $module:ident: $kind:ident $file:literal;)*) => {$(
        $(#[$about])*
        pub mod $module {
            use crate::$kind;

            kubers_mod_macros::names_from!($kind, $file);
        }
    )*};
}

lists! {
    /// The game's blocks.
    blocks: Block "names/blocks.txt";
    /// The game's items, those of its blocks among them.
    items: Item "names/items.txt";
    /// The game's creatures.
    mobs: MobKind "names/mobs.txt";
    /// The game's fluids.
    fluids: Fluid "names/fluids.txt";
    /// The game's groups of items, for recipes and slots that take any of them.
    tags: Tag "names/tags.txt";
    /// The game's sounds.
    sounds: Sound "names/sounds.txt";
    /// The game's effects.
    effects: Effect "names/effects.txt";
    /// The game's particles.
    particles: Particle "names/particles.txt";
    /// The game's biomes, and groups of them such as `IS_FOREST`.
    biomes: Biome "names/biomes.txt";
}

macro_rules! causes {
    ($($cause:ident $name:literal)*) => {
        /// What hurts someone.
        #[derive(Debug, Clone, PartialEq, Eq)]
        #[expect(missing_docs, reason = "they say it themselves")]
        pub enum Cause {
            $($cause,)*
            /// Something of another mod, by its whole name.
            Other(String),
        }

        impl Cause {
            pub(crate) fn from_id(id: &str) -> Self {
                match id.strip_prefix("minecraft:") {
                    $(Some($name) => Self::$cause,)*
                    _ => Self::Other(id.to_owned()),
                }
            }
        }
    };
}

causes! {
    Arrow "arrow" BadRespawnPoint "bad_respawn_point" Cactus "cactus" Campfire "campfire"
    Cramming "cramming" DragonBreath "dragon_breath" Drown "drown" DryOut "dry_out"
    EnderPearl "ender_pearl" Explosion "explosion" Fall "fall" FallingAnvil "falling_anvil"
    FallingBlock "falling_block" FallingStalactite "falling_stalactite" Fireball "fireball"
    Fireworks "fireworks" FlyIntoWall "fly_into_wall" Freeze "freeze" Generic "generic"
    GenericKill "generic_kill" HotFloor "hot_floor" InFire "in_fire" InWall "in_wall"
    IndirectMagic "indirect_magic" Lava "lava" LightningBolt "lightning_bolt"
    MaceSmash "mace_smash" Magic "magic" MobAttack "mob_attack"
    MobAttackNoAggro "mob_attack_no_aggro" MobProjectile "mob_projectile" OnFire "on_fire"
    OutOfWorld "out_of_world" OutsideBorder "outside_border" PlayerAttack "player_attack"
    PlayerExplosion "player_explosion" SonicBoom "sonic_boom" Spear "spear" Spit "spit"
    Stalagmite "stalagmite" Starve "starve" Sting "sting" SweetBerryBush "sweet_berry_bush"
    Thorns "thorns" Thrown "thrown" Trident "trident"
    UnattributedFireball "unattributed_fireball" WindCharge "wind_charge" Wither "wither"
    WitherSkull "wither_skull"
}
