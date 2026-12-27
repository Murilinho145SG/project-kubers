//! The calls into the game.

#[cfg(target_arch = "wasm32")]
pub(crate) use game::*;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use crate::testing::host::*;

/// What kubers offers to the mod. Each call gets what [`Writer`] wrote down, as
/// where it is and how long, and answers with a number.
#[cfg(target_arch = "wasm32")]
mod game {
    #![expect(unsafe_code, reason = "how a program calls what runs it")]

    use crate::player::EntityId;
    use crate::wire::{Reader, Writer};
    use crate::{
        Bar, Block, Direction, Item, Look, Mob, MobKind, Place, Player, Screen, Slots, Stack, Text,
        WorldError,
    };

    macro_rules! calls {
        ($($name:ident)*) => {
            mod imported {
                #[link(wasm_import_module = "kubers")]
                unsafe extern "C" {
                    $(pub(super) fn $name(request: *const u8, length: usize) -> i32;)*
                }
            }

            $(fn $name(request: $crate::wire::Writer) -> i32 {
                // SAFETY: the game only reads what was written down, and only
                // during the call.
                unsafe { imported::$name(request.0.as_ptr(), request.0.len()) }
            })*
        };
    }

    mod fluid;

    pub(crate) use fluid::*;

    // The names that functions of this module have, with what they do before
    // or after the call, end in an underscore here.
    calls! {
        answer_ log_ panicked_ announce_ random_
        block_at_ set_block_ wake_after_ play_sound_
        say_ show_ player_place_ held_ count_ give_ take_
        now_ dimension_ is_day_ is_raining_ command_ players_
        look_at_ set_look_ front_ is_powered_ light_ break_block_ drop_item_ particles_ explode_
        title_ teleport_ is_sneaking_ is_creative_ health_ heal_ hurt_ effect_ experience_
        contents_ insert_ extract_ energy_ add_energy_ use_energy_
        offer_item_ request_item_ offer_energy_ set_bar_ set_text_ open_block_ open_screen_
        wears_ wear_held_ mobs_near_ summon_ mob_place_ mob_health_ heal_mob_ hurt_mob_ mob_effect_
        walk_mob_ move_mob_ mob_attack_ calm_mob_ name_mob_ remove_mob_ play_mob_
    }

    mod reply {
        #[link(wasm_import_module = "kubers")]
        unsafe extern "C" {
            pub(super) fn reply(into: *mut u8);
        }
    }

    /// The bytes that come with an answer that is their number, or none with a
    /// negative one.
    fn reply(length: i32) -> Option<Vec<u8>> {
        let mut bytes = vec![0; usize::try_from(length).ok()?];
        // SAFETY: the game writes as many bytes as it has just said.
        unsafe { reply::reply(bytes.as_mut_ptr()) };
        Some(bytes)
    }

    fn text(length: i32) -> Option<String> {
        String::from_utf8(reply(length)?).ok()
    }

    fn whole(number: u32) -> i32 {
        i32::try_from(number).unwrap_or(i32::MAX)
    }

    fn to(id: EntityId) -> Writer {
        Writer::default().id(id)
    }

    /// Leaves what the mod answers to something that it was asked.
    pub(crate) fn answer(answer: Writer) {
        answer_(answer);
    }

    pub(crate) fn log(text: &str) {
        log_(Writer::default().text(text));
    }

    pub(crate) fn panicked(text: &str) {
        panicked_(Writer::default().text(text));
    }

    pub(crate) fn announce(text: &str) {
        announce_(Writer::default().text(text));
    }

    pub(crate) fn random() -> u32 {
        random_(Writer::default()).cast_unsigned()
    }

    pub(crate) fn block_at(place: Place) -> Option<Block> {
        text(block_at_(Writer::default().place(place))).map(Block::from)
    }

    pub(crate) fn set_block(place: Place, block: &Block) -> Result<(), WorldError> {
        WorldError::check(set_block_(Writer::default().place(place).text(block.id())))
    }

    pub(crate) fn wake_after(place: Place, ticks: u32) -> Result<(), WorldError> {
        WorldError::check(wake_after_(
            Writer::default().place(place).number(whole(ticks)),
        ))
    }

    pub(crate) fn play_sound(place: Place, sound: &str) -> Result<(), WorldError> {
        WorldError::check(play_sound_(Writer::default().place(place).text(sound)))
    }

    pub(crate) fn say(player: EntityId, text: &str) {
        say_(to(player).text(text));
    }

    pub(crate) fn show(player: EntityId, text: &str) {
        show_(to(player).text(text));
    }

    pub(crate) fn player_place(player: EntityId) -> Option<Place> {
        Reader(&reply(player_place_(to(player)))?).place()
    }

    pub(crate) fn held(player: EntityId) -> Option<Item> {
        text(held_(to(player))).map(Item::from)
    }

    pub(crate) fn count(player: EntityId, item: &Item) -> u32 {
        u32::try_from(count_(to(player).text(item.id()))).unwrap_or(0)
    }

    pub(crate) fn give(player: EntityId, item: &Item, count: u32) -> Result<(), WorldError> {
        WorldError::check(give_(to(player).text(item.id()).number(whole(count))))
    }

    pub(crate) fn take(player: EntityId, item: &Item, count: u32) -> Result<(), WorldError> {
        WorldError::check(take_(to(player).text(item.id()).number(whole(count))))
    }

    pub(crate) fn now() -> u64 {
        let bytes = reply(now_(Writer::default())).and_then(|bytes| bytes.try_into().ok());
        bytes.map_or(0, u64::from_le_bytes)
    }

    pub(crate) fn dimension() -> String {
        text(dimension_(Writer::default())).unwrap_or_default()
    }

    pub(crate) fn is_day() -> bool {
        is_day_(Writer::default()) != 0
    }

    pub(crate) fn is_raining() -> bool {
        is_raining_(Writer::default()) != 0
    }

    /// Gives what went wrong, if anything did.
    pub(crate) fn command(command: &str) -> Option<String> {
        text(command_(Writer::default().text(command)))
    }

    pub(crate) fn players() -> Vec<Player> {
        let bytes = reply(players_(Writer::default())).unwrap_or_default();
        let mut players = Reader(&bytes);
        std::iter::from_fn(|| players.player()).collect()
    }

    fn at(place: Place) -> Writer {
        Writer::default().place(place)
    }

    pub(crate) fn look_at(place: Place) -> Option<Look> {
        text(look_at_(at(place))).map(Look::from)
    }

    pub(crate) fn set_look(place: Place, look: &Look) -> Result<(), WorldError> {
        WorldError::check(set_look_(at(place).text(look.id())))
    }

    pub(crate) fn front(place: Place) -> Option<Direction> {
        Direction::from_number(front_(at(place)))
    }

    pub(crate) fn is_powered(place: Place) -> bool {
        is_powered_(at(place)) != 0
    }

    pub(crate) fn light(place: Place) -> u8 {
        u8::try_from(light_(at(place))).unwrap_or(0)
    }

    pub(crate) fn break_block(place: Place, drops: bool) -> Result<(), WorldError> {
        WorldError::check(break_block_(at(place).number(drops.into())))
    }

    pub(crate) fn drop_item(place: Place, item: &Item, count: u32) -> Result<(), WorldError> {
        WorldError::check(drop_item_(at(place).text(item.id()).number(whole(count))))
    }

    pub(crate) fn particles(place: Place, kind: &str, count: u32) -> Result<(), WorldError> {
        WorldError::check(particles_(at(place).text(kind).number(whole(count))))
    }

    pub(crate) fn explode(place: Place, power: f32) -> Result<(), WorldError> {
        WorldError::check(explode_(at(place).decimal(power)))
    }

    pub(crate) fn title(player: EntityId, text: &str, below: &str) {
        title_(to(player).text(text).text(below));
    }

    pub(crate) fn teleport(player: EntityId, place: Place) -> Result<(), WorldError> {
        WorldError::check(teleport_(to(player).place(place)))
    }

    pub(crate) fn is_sneaking(player: EntityId) -> bool {
        is_sneaking_(to(player)) != 0
    }

    pub(crate) fn is_creative(player: EntityId) -> bool {
        is_creative_(to(player)) != 0
    }

    pub(crate) fn health(player: EntityId) -> f32 {
        f32::from_bits(health_(to(player)).cast_unsigned())
    }

    pub(crate) fn heal(player: EntityId, half_hearts: f32) {
        heal_(to(player).decimal(half_hearts));
    }

    pub(crate) fn hurt(player: EntityId, half_hearts: f32) {
        hurt_(to(player).decimal(half_hearts));
    }

    pub(crate) fn effect(
        player: EntityId,
        effect: &str,
        seconds: u32,
        level: u8,
    ) -> Result<(), WorldError> {
        let request = to(player).text(effect).number(whole(seconds));
        WorldError::check(effect_(request.number(level.into())))
    }

    pub(crate) fn experience(player: EntityId, points: u32) {
        experience_(to(player).number(whole(points)));
    }

    pub(crate) fn contents(place: Place, slots: &Slots) -> Option<Vec<Option<Stack>>> {
        let bytes = reply(contents_(at(place).text(slots.id())))?;
        let mut stacks = Reader(&bytes);
        let stack = || {
            let item = stacks.text()?;
            let count = u32::try_from(stacks.number()?).ok()?;
            Some((count > 0).then(|| Stack {
                item: item.into(),
                count,
            }))
        };
        Some(std::iter::from_fn(stack).collect())
    }

    pub(crate) fn insert(
        place: Place,
        slots: &Slots,
        item: &Item,
        count: u32,
    ) -> Result<(), WorldError> {
        let request = at(place).text(slots.id()).text(item.id());
        WorldError::check(insert_(request.number(whole(count))))
    }

    pub(crate) fn extract(
        place: Place,
        slots: &Slots,
        item: &Item,
        count: u32,
    ) -> Result<(), WorldError> {
        let request = at(place).text(slots.id()).text(item.id());
        WorldError::check(extract_(request.number(whole(count))))
    }

    pub(crate) fn energy(place: Place) -> Option<u32> {
        u32::try_from(energy_(at(place))).ok()
    }

    pub(crate) fn add_energy(place: Place, amount: u32) -> Result<u32, WorldError> {
        WorldError::check_amount(add_energy_(at(place).number(whole(amount))))
    }

    pub(crate) fn use_energy(place: Place, amount: u32) -> Result<(), WorldError> {
        WorldError::check(use_energy_(at(place).number(whole(amount))))
    }

    pub(crate) fn offer_item(
        place: Place,
        side: Direction,
        item: &Item,
        count: u32,
    ) -> Result<u32, WorldError> {
        let request = at(place).number(side.number()).text(item.id());
        WorldError::check_amount(offer_item_(request.number(whole(count))))
    }

    pub(crate) fn request_item(
        place: Place,
        side: Direction,
        item: &Item,
        count: u32,
    ) -> Result<u32, WorldError> {
        let request = at(place).number(side.number()).text(item.id());
        WorldError::check_amount(request_item_(request.number(whole(count))))
    }

    pub(crate) fn offer_energy(
        place: Place,
        side: Direction,
        amount: u32,
    ) -> Result<u32, WorldError> {
        let request = at(place).number(side.number());
        WorldError::check_amount(offer_energy_(request.number(whole(amount))))
    }

    pub(crate) fn set_bar(place: Place, bar: &Bar, thousandths: u32) -> Result<(), WorldError> {
        WorldError::check(set_bar_(
            at(place).text(bar.id()).number(whole(thousandths)),
        ))
    }

    pub(crate) fn set_text(place: Place, text: &Text, content: &str) -> Result<(), WorldError> {
        WorldError::check(set_text_(at(place).text(text.id()).text(content)))
    }

    pub(crate) fn open_block(player: EntityId, place: Place) -> Result<(), WorldError> {
        WorldError::check(open_block_(to(player).place(place)))
    }

    pub(crate) fn open_screen(
        player: EntityId,
        screen: &Screen,
        texts: &[(&Text, &str)],
    ) -> Result<(), WorldError> {
        let many = i32::try_from(texts.len()).unwrap_or(i32::MAX);
        let request = to(player).text(screen.id()).number(many);
        let request = texts.iter().fold(request, |request, (text, content)| {
            request.text(text.id()).text(content)
        });
        WorldError::check(open_screen_(request))
    }

    pub(crate) fn wears(player: EntityId, item: &Item) -> bool {
        wears_(to(player).text(item.id())) != 0
    }

    pub(crate) fn wear_held(player: EntityId, uses: u32) {
        wear_held_(to(player).number(whole(uses)));
    }

    pub(crate) fn mobs_near(place: Place, distance: f32, kind: Option<&MobKind>) -> Vec<Mob> {
        let request = at(place).decimal(distance);
        let bytes = reply(mobs_near_(request.text(kind.map_or("", MobKind::id))));
        let bytes = bytes.unwrap_or_default();
        let mut mobs = Reader(&bytes);
        std::iter::from_fn(|| mobs.mob()).collect()
    }

    pub(crate) fn summon(place: Place, kind: &MobKind) -> Result<Mob, WorldError> {
        let answer = summon_(at(place).text(kind.id()));
        let mob = reply(answer).and_then(|bytes| Reader(&bytes).mob());
        mob.ok_or_else(|| {
            WorldError::check(-answer)
                .err()
                .unwrap_or(WorldError::OutOfReach)
        })
    }

    pub(crate) fn mob_place(mob: EntityId) -> Option<Place> {
        Reader(&reply(mob_place_(to(mob)))?).place()
    }

    pub(crate) fn mob_health(mob: EntityId) -> f32 {
        f32::from_bits(mob_health_(to(mob)).cast_unsigned())
    }

    pub(crate) fn heal_mob(mob: EntityId, half_hearts: f32) -> Result<(), WorldError> {
        WorldError::check(heal_mob_(to(mob).decimal(half_hearts)))
    }

    pub(crate) fn hurt_mob(mob: EntityId, half_hearts: f32) -> Result<(), WorldError> {
        WorldError::check(hurt_mob_(to(mob).decimal(half_hearts)))
    }

    pub(crate) fn mob_effect(
        mob: EntityId,
        effect: &str,
        seconds: u32,
        level: u8,
    ) -> Result<(), WorldError> {
        let request = to(mob).text(effect).number(whole(seconds));
        WorldError::check(mob_effect_(request.number(level.into())))
    }

    pub(crate) fn walk_mob(mob: EntityId, place: Place, speed: f32) -> Result<(), WorldError> {
        WorldError::check(walk_mob_(to(mob).place(place).decimal(speed)))
    }

    pub(crate) fn move_mob(mob: EntityId, place: Place) -> Result<(), WorldError> {
        WorldError::check(move_mob_(to(mob).place(place)))
    }

    pub(crate) fn mob_attack(mob: EntityId, whom: EntityId) -> Result<(), WorldError> {
        WorldError::check(mob_attack_(to(mob).id(whom)))
    }

    pub(crate) fn calm_mob(mob: EntityId) -> Result<(), WorldError> {
        WorldError::check(calm_mob_(to(mob)))
    }

    pub(crate) fn name_mob(mob: EntityId, name: &str) -> Result<(), WorldError> {
        WorldError::check(name_mob_(to(mob).text(name)))
    }

    pub(crate) fn play_mob(mob: EntityId, animation: &str) -> Result<(), WorldError> {
        WorldError::check(play_mob_(to(mob).text(animation)))
    }

    pub(crate) fn remove_mob(mob: EntityId) -> Result<(), WorldError> {
        WorldError::check(remove_mob_(to(mob)))
    }
}
