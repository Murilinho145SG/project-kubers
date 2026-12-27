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

    use crate::player::PlayerId;
    use crate::wire::{Reader, Writer};
    use crate::{Block, Direction, Item, Look, Place, Player, WorldError};

    macro_rules! calls {
        ($($name:ident)*) => {
            mod imported {
                #[link(wasm_import_module = "kubers")]
                unsafe extern "C" {
                    $(pub(super) fn $name(request: *const u8, length: usize) -> i32;)*
                }
            }

            $(fn $name(request: Writer) -> i32 {
                // SAFETY: the game only reads what was written down, and only
                // during the call.
                unsafe { imported::$name(request.0.as_ptr(), request.0.len()) }
            })*
        };
    }

    // The names that functions of this module have, with what they do before
    // or after the call, end in an underscore here.
    calls! {
        log_ panicked_ announce_ random_
        block_at_ set_block_ wake_after_ play_sound_
        say_ show_ player_place_ held_ count_ give_ take_
        now_ dimension_ is_day_ is_raining_ command_ players_
        look_at_ set_look_ front_ is_powered_ light_ break_block_ drop_item_ particles_ explode_
        title_ teleport_ is_sneaking_ is_creative_ health_ heal_ hurt_ effect_ experience_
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

    fn to(player: PlayerId) -> Writer {
        Writer::default().player(player)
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

    pub(crate) fn say(player: PlayerId, text: &str) {
        say_(to(player).text(text));
    }

    pub(crate) fn show(player: PlayerId, text: &str) {
        show_(to(player).text(text));
    }

    pub(crate) fn player_place(player: PlayerId) -> Option<Place> {
        Reader(&reply(player_place_(to(player)))?).place()
    }

    pub(crate) fn held(player: PlayerId) -> Option<Item> {
        text(held_(to(player))).map(Item::from)
    }

    pub(crate) fn count(player: PlayerId, item: &Item) -> u32 {
        u32::try_from(count_(to(player).text(item.id()))).unwrap_or(0)
    }

    pub(crate) fn give(player: PlayerId, item: &Item, count: u32) -> Result<(), WorldError> {
        WorldError::check(give_(to(player).text(item.id()).number(whole(count))))
    }

    pub(crate) fn take(player: PlayerId, item: &Item, count: u32) -> Result<(), WorldError> {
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

    pub(crate) fn title(player: PlayerId, text: &str, below: &str) {
        title_(to(player).text(text).text(below));
    }

    pub(crate) fn teleport(player: PlayerId, place: Place) -> Result<(), WorldError> {
        WorldError::check(teleport_(to(player).place(place)))
    }

    pub(crate) fn is_sneaking(player: PlayerId) -> bool {
        is_sneaking_(to(player)) != 0
    }

    pub(crate) fn is_creative(player: PlayerId) -> bool {
        is_creative_(to(player)) != 0
    }

    pub(crate) fn health(player: PlayerId) -> f32 {
        f32::from_bits(health_(to(player)).cast_unsigned())
    }

    pub(crate) fn heal(player: PlayerId, half_hearts: f32) {
        heal_(to(player).decimal(half_hearts));
    }

    pub(crate) fn hurt(player: PlayerId, half_hearts: f32) {
        hurt_(to(player).decimal(half_hearts));
    }

    pub(crate) fn effect(
        player: PlayerId,
        effect: &str,
        seconds: u32,
        level: u8,
    ) -> Result<(), WorldError> {
        let request = to(player).text(effect).number(whole(seconds));
        WorldError::check(effect_(request.number(level.into())))
    }

    pub(crate) fn experience(player: PlayerId, points: u32) {
        experience_(to(player).number(whole(points)));
    }
}
