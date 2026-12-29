//! What a report says, for each language to put in its own words.

use kubers_version::{Bound, Interval, Placement, VersionRange};

/// The sentences of a report. Each language owns whole sentences, since
/// word order and plurals do not carry over.
pub(crate) trait Phrases {
    fn mods(&self, count: usize) -> String;
    fn verdict(&self, problems: usize) -> String;
    fn warnings_heading(&self) -> &'static str;

    fn missing(&self, id: &str) -> String;
    fn wrong_version(&self, name: &str, version: &str, placement: Placement) -> String;
    fn wrong_platform(&self, count: usize, platform: &str, version: &str) -> String;
    fn incompatible(&self, by: &str, with: &str) -> String;
    fn foreign(&self, file: &str, loaders: &str) -> String;
    fn unreadable(&self, file: &str) -> String;

    fn asks(&self, name: &str, versions: &str) -> String;
    fn needed_by(&self, names: &str) -> String;
    fn and_more(&self, count: usize) -> String;
    fn blocked(&self, count: usize) -> String;
    fn file(&self, file: &str) -> String;
    fn inside(&self, file: &str) -> String;
    fn reason(&self, reason: &str) -> String;
    fn detail(&self, detail: &str) -> String;

    fn install(&self, id: &str, versions: &str) -> String;
    fn replace(&self, name: &str, versions: &str, placement: Placement) -> String;
    fn none_fits(&self, name: &str) -> String;
    fn match_minecraft(&self, version: &str) -> String;
    fn match_loader(&self, loader: &str) -> String;
    fn match_foreign(&self, loader: &str) -> String;
    fn keep_one(&self) -> &'static str;
    fn download_again(&self) -> &'static str;

    fn incomplete_game(&self, count: usize) -> String;
    fn download_game(&self) -> &'static str;
    fn crash_heading(&self) -> &'static str;
    fn unknown_crash(&self) -> &'static str;
    fn missing_unknown(&self, package: &str) -> String;
    fn for_your_game(&self) -> &'static str;
    fn see_mod_page(&self) -> &'static str;
    fn made_for_other(&self, count: usize, name: &str) -> String;
    fn update_these(&self, name: &str) -> String;
    fn client_only(&self, count: usize) -> String;
    fn take_off_server(&self) -> &'static str;
    fn update_both(&self, name: &str) -> String;
    fn failed_to_load(&self, name: &str) -> String;
    fn failed_mixin(&self, name: &str) -> String;
    fn suspect(&self, name: &str) -> String;
    fn surfaced_in(&self, library: &str, main: &str) -> String;
    fn try_again(&self) -> &'static str;
    fn update_or_remove(&self, name: &str) -> String;
    fn changed_game_code(&self) -> &'static str;
    fn remove_one_by_one(&self) -> &'static str;
    fn broken_thing(&self, thing: &str, name: &str) -> String;
    fn update_or_report(&self, name: &str) -> String;
    fn out_of_memory(&self, limit: Option<&str>) -> String;
    fn give_more_memory(&self) -> &'static str;
    fn old_java(&self, needed: u32) -> String;
    fn pick_java(&self, needed: u32) -> String;
    fn graphics_crash(&self) -> &'static str;
    fn update_graphics(&self) -> &'static str;
    fn native_crash(&self, library: &str) -> String;
    fn no_system_memory(&self) -> &'static str;
    fn killed(&self) -> &'static str;
    fn close_programs(&self) -> &'static str;
    fn ask_for_help(&self) -> &'static str;

    fn duplicate(&self, name: &str, used: &str, ignored: &str) -> String;
    fn discouraged(&self, by: &str, with: &str) -> String;
    fn not_a_mod(&self, file: &str) -> String;

    fn not_loaded(&self) -> &'static str;
    fn why_not_opened(&self) -> &'static str;
    fn check_connection(&self) -> &'static str;

    fn any_version(&self) -> &'static str;
    fn or_newer(&self, version: &str) -> String;
    fn newer_than(&self, version: &str) -> String;
    fn up_to(&self, version: &str) -> String;
    fn older_than(&self, version: &str) -> String;
    fn both(&self, min: &str, max: &str) -> String;
    fn or(&self) -> &'static str;
}

/// Puts a range in words, such as "6.0 or newer".
pub(crate) fn versions(phrases: &dyn Phrases, range: &VersionRange) -> String {
    if range.is_any() {
        return phrases.any_version().to_owned();
    }
    let intervals: Vec<_> = range
        .intervals()
        .iter()
        .map(|interval| describe(phrases, interval))
        .collect();
    intervals.join(phrases.or())
}

fn describe(phrases: &dyn Phrases, Interval { min, max }: &Interval) -> String {
    let least = |bound: &Bound| {
        if bound.inclusive {
            phrases.or_newer(shown(bound))
        } else {
            phrases.newer_than(shown(bound))
        }
    };
    let most = |bound: &Bound| {
        if bound.inclusive {
            phrases.up_to(shown(bound))
        } else {
            phrases.older_than(shown(bound))
        }
    };
    match (min, max) {
        (Some(min), Some(max)) if min.version == max.version => min.version.clone(),
        (Some(min), Some(max)) => phrases.both(&least(min), &most(max)),
        (Some(min), None) => least(min),
        (None, Some(max)) => most(max),
        (None, None) => phrases.any_version().to_owned(),
    }
}

/// Fabric marks "before any prerelease" with a trailing dash, which means
/// nothing to a player.
fn shown(bound: &Bound) -> &str {
    bound.version.trim_end_matches('-')
}
