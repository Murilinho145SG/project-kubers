use md5::{Digest, Md5};

/// Whether the game takes a name for a player.
#[must_use]
pub fn is_player_name(name: &str) -> bool {
    let is_right = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    (3..=16).contains(&name.len()) && name.chars().all(is_right)
}

/// The UUID that the game's own servers give a player when they do not ask
/// Mojang, and other launchers too.
#[must_use]
pub fn offline_uuid(name: &str) -> u128 {
    let mut uuid: [u8; 16] = Md5::digest(format!("OfflinePlayer:{name}")).into();
    uuid[6] = uuid[6] & 0x0f | 0x30;
    uuid[8] = uuid[8] & 0x3f | 0x80;
    u128::from_be_bytes(uuid)
}
