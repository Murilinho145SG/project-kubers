//! What blocks hold and their screens show, for kubers' part in the game.

use serde_json::{Value as Json, json};

use super::{Area, Color, Fills, Shown};
use crate::data::ingredient;
use crate::manifest::{Block, Manifest};

impl Shown<'_> {
    /// For kubers' part in the game, where `Layout.java` has the same.
    pub(crate) fn layout(self, manifest: &Manifest) -> Json {
        let slots = self.slots.iter().map(|(id, slots)| {
            json!({
                "id": id,
                "x": slots.at[0],
                "y": slots.at[1],
                "columns": slots.size[0],
            })
        });
        let tanks = self.tanks.iter().map(|(id, tank)| {
            let Area { at, size } = tank.area();
            json!({"id": id, "x": at[0], "y": at[1], "width": size[0], "height": size[1]})
        });
        let bars = self.screen.bars.iter().map(|(id, bar)| {
            let Area { at, size } = bar.area();
            json!({
                "id": id,
                "x": at[0], "y": at[1], "width": size[0], "height": size[1],
                "kind": match bar.fills {
                    Fills::Arrow => "arrow",
                    Fills::Right => "right",
                    Fills::Up => "up",
                },
                "color": bar.color().number(),
                "energy": bar.shows.is_some(),
            })
        });
        let buttons = self.screen.buttons.iter().map(|(id, button)| {
            let Area { at, size } = button.area();
            let item = button.item.as_ref();
            json!({
                "id": id,
                "x": at[0], "y": at[1], "width": size[0], "height": size[1],
                "item": item.and_then(|item| manifest.full_name(item).ok()),
            })
        });
        let texts = self.screen.texts.iter().map(|(id, text)| {
            json!({
                "id": id,
                "x": text.at[0], "y": text.at[1],
                "color": text.color.unwrap_or(Color(0x0040_4040)).number(),
                "given": text.says.is_some(),
            })
        });
        json!({
            "id": self.id,
            "width": self.width(),
            "height": self.height(),
            "inventory": self.inventory(),
            "slots": slots.collect::<Vec<_>>(),
            "tanks": tanks.collect::<Vec<_>>(),
            "bars": bars.collect::<Vec<_>>(),
            "buttons": buttons.collect::<Vec<_>>(),
            "texts": texts.collect::<Vec<_>>(),
        })
    }
}

/// What a block holds, for kubers' part in the game, or nothing when it is only
/// a block.
pub(crate) fn storage(manifest: &Manifest, block: &Block) -> Json {
    let holds_none = block.slots.is_empty() && block.tanks.is_empty() && block.energy.is_none();
    if holds_none && block.screen.is_none() {
        return Json::Null;
    }
    let slots = block.slots.iter().map(|(id, slots)| {
        let takes = slots.takes.as_ref().map(|takes| {
            let names = takes
                .iter()
                .filter_map(|name| ingredient(manifest, name).ok());
            names.collect::<Vec<_>>()
        });
        json!({
            "id": id,
            "count": slots.count(),
            "kind": slots.kind.name(),
            "takes": takes,
        })
    });
    json!({
        "slots": slots.collect::<Vec<_>>(),
        "tanks": block
            .tanks
            .iter()
            .map(|(id, tank)| tank.json(manifest, id))
            .collect::<Vec<_>>(),
        "energy": block.energy.as_ref().map(|energy| json!({
            "holds": energy.holds,
            "takes": energy.takes.unwrap_or(energy.holds),
            "gives": energy.gives,
        })),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::storage;
    use crate::manifest;
    use crate::screen::all;

    const CRUSHER: &str = r##"
        id = "ores"
        name = "Ores"
        version = "1"
        [items.dust]
        name = "Dust"
        [blocks.crusher]
        name = "Crusher"
        energy = { holds = 10000, takes = 100 }
        slots.ore = { at = [44, 35], kind = "input", takes = ["#c:ores", "dust"] }
        slots.dust = { at = [116, 35], size = [2, 1], kind = "output" }
        screen.bars.progress = { at = [76, 36] }
        screen.bars.power = { at = [8, 18], fills = "up", shows = "energy" }
        screen.buttons.start = { at = [70, 58], name = "Start", size = [40, 14] }
    "##;

    #[test]
    fn a_screen_is_as_large_as_what_is_on_it() {
        let manifest = manifest::parse_toml(CRUSHER).expect("it is right");
        let shown = all(&manifest).next().expect("it has one");
        let layout = shown.layout(&manifest);
        // The energy goes down to 72, like the slots of a chest, which has the
        // player's slots at 85 and is 168 high.
        assert_eq!(layout["inventory"], 85);
        assert_eq!(layout["height"], 168);
        assert_eq!(
            layout["slots"][1],
            json!({"id": "ore", "x": 44, "y": 35, "columns": 1})
        );

        let held = storage(&manifest, &manifest.blocks["crusher"]);
        assert_eq!(held["slots"][0]["count"], 2);
        assert_eq!(held["slots"][1]["takes"], json!(["#c:ores", "ores:dust"]));
        assert_eq!(
            held["energy"],
            json!({"holds": 10000, "takes": 100, "gives": 0})
        );
    }

    #[test]
    fn what_players_could_not_use_is_named() {
        for (wrong, by, what) in [
            ("at = [116, 35]", "at = [60, 35]", "over"),
            ("at = [76, 36]", "at = [170, 36]", "outside"),
            ("energy = { holds = 10000, takes = 100 }", "", "energy"),
            ("[2, 1]", "[2, 0]", "from 1 to 162"),
            ("\"dust\"]", "\"gravel\"]", "gravel"),
        ] {
            let error = manifest::parse_toml(&CRUSHER.replace(wrong, by)).expect_err(what);
            assert!(error.contains(what) && error.contains("crusher"), "{error}");
        }
    }
}
