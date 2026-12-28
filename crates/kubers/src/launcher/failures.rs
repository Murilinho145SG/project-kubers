//! Telling the launcher's window what went wrong, by what a player can do
//! about it.

use std::error::Error;

use kubers_accounts::AccountError;
use kubers_launcher::Failure;
use kubers_market::MarketError;
use kubers_net::NetError;

/// Looks through an error and what caused it for something that the window
/// has words for.
pub(super) fn fail(error: impl Into<anyhow::Error>) -> Failure {
    let error = error.into();
    let known = error.chain().find_map(known);
    known.unwrap_or_else(|| Failure::Other(format!("{error:#}")))
}

fn known(cause: &(dyn Error + 'static)) -> Option<Failure> {
    if let Some(error) = cause.downcast_ref() {
        return match error {
            AccountError::Name => Some(Failure::BadName),
            AccountError::Taken => Some(Failure::NameTaken),
            AccountError::File { .. } => None,
        };
    }
    if let Some(error) = cause.downcast_ref() {
        return match error {
            MarketError::NoKey => Some(Failure::NoKey),
            MarketError::KeyRefused => Some(Failure::KeyRefused),
            MarketError::NoFile(name) => Some(Failure::NoFile(name.clone())),
            MarketError::Net(error) => net(error),
            MarketError::BadFile(_) | MarketError::Gone(_) => None,
        };
    }
    if let Some(kubers_skins::SkinError::NoSkin) = cause.downcast_ref() {
        return Some(Failure::NoSkin);
    }
    if let Some(kubers_minecraft::MinecraftError::Net(error)) = cause.downcast_ref() {
        return net(error);
    }
    cause.downcast_ref().and_then(net)
}

fn net(error: &NetError) -> Option<Failure> {
    match error {
        NetError::Request { .. } => Some(Failure::NoInternet),
        NetError::Cancelled => Some(Failure::Cancelled),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn causes_are_found_however_deep() {
        let error = anyhow::Error::from(MarketError::Net(NetError::Cancelled)).context("outer");
        assert_eq!(fail(error), Failure::Cancelled);
        let error = kubers_minecraft::MinecraftError::Net(NetError::Cancelled);
        assert_eq!(fail(error), Failure::Cancelled);
        assert_eq!(fail(AccountError::Taken), Failure::NameTaken);
        let error = anyhow::anyhow!("inner").context("outer");
        assert_eq!(fail(error), Failure::Other("outer: inner".into()));
    }
}
