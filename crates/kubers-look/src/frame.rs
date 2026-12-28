//! What is around a window: its edge, the bar to move it by, and its buttons.
//! kubers draws them itself, for systems do that in ways that do not go with
//! it, or not at all. macOS keeps its own, which players look for on the left.

use eframe::egui::{
    Area, Context, CornerRadius, CursorIcon, Id, Order, Painter, PointerState, Pos2, Rect,
    ResizeDirection, Response, Sense, Stroke, StrokeKind, Ui, ViewportBuilder, ViewportCommand,
    pos2, vec2,
};

use crate::style;

const IS_OWN: bool = !cfg!(target_os = "macos");
/// How round the window's corners are.
const ROUND: u8 = 12;
/// How high the bar at the top is. Nothing but its buttons should be there.
pub const BAR: f32 = if IS_OWN { 40.0 } else { 14.0 };
const BUTTON: f32 = 34.0;
/// How near to the edge the pointer has to be to change the size.
const EDGE: f32 = 6.0;
/// The corners take more, since they are harder to hit.
const CORNER: f32 = 16.0;

/// What there is behind the window, seen past its round corners.
pub const CLEAR: [f32; 4] = [0.0; 4];

/// Has the system leave the edge of a window to kubers.
#[must_use]
pub fn undecorated(window: ViewportBuilder) -> ViewportBuilder {
    if IS_OWN {
        window.with_decorations(false).with_transparent(true)
    } else {
        window
    }
}

/// The corners of what fills the left of a window.
#[must_use]
pub fn left_corners(ctx: &Context) -> CornerRadius {
    CornerRadius {
        ne: 0,
        se: 0,
        ..corners(ctx)
    }
}

/// Shows a window's content, which leaves room for [`BAR`] and does not paint
/// over the corners.
pub fn show(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    let ctx = ui.ctx().clone();
    let window = ctx.viewport_rect();
    let corners = corners(&ctx);
    ui.painter().rect_filled(window, corners, style::BACKGROUND);
    let bar = Rect::from_min_size(window.min, vec2(window.width(), BAR));
    let bar = IS_OWN.then(|| ui.interact(bar, Id::unique("bar"), Sense::click_and_drag()));
    content(ui);
    let mut is_resizing = false;
    if let Some(bar) = bar {
        let line = Stroke::new(1.0, style::LINE);
        let painter = ctx.layer_painter(ui.layer_id());
        painter.rect_stroke(window, corners, line, StrokeKind::Inside);
        buttons(&ctx, window);
        move_by(&ctx, &bar);
        is_resizing = !is_maximized(&ctx) && resize(&ctx, window);
    }
    if !is_resizing {
        point_out(&ctx);
    }
}

fn is_maximized(ctx: &Context) -> bool {
    let is_so = |maximized: Option<bool>| maximized == Some(true);
    ctx.input(|input| is_so(input.viewport().maximized) || is_so(input.viewport().fullscreen))
}

fn corners(ctx: &Context) -> CornerRadius {
    if IS_OWN && !is_maximized(ctx) {
        CornerRadius::same(ROUND)
    } else {
        CornerRadius::ZERO
    }
}

fn move_by(ctx: &Context, bar: &Response) {
    if bar.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized(ctx)));
    } else if bar.drag_started() {
        hand_over(ctx, ViewportCommand::StartDrag);
    }
}

/// Lets the system go on with what the pointer has begun. It keeps to itself
/// that the button is let go, and a pointer that still seems to hold the bar
/// would hover over nothing else until the next click.
fn hand_over(ctx: &Context, command: ViewportCommand) {
    ctx.send_viewport_cmd(command);
    ctx.input_mut(|input| input.pointer = PointerState::default());
    ctx.stop_dragging();
}

/// Draws what is on a button.
type Shape = fn(&Painter, Pos2, Stroke);

/// The three buttons, above all else, so that a window with a question open
/// can be closed too.
fn buttons(ctx: &Context, window: Rect) {
    let is_maximized = is_maximized(ctx);
    let shapes: [(Shape, ViewportCommand); 3] = [
        (minimize, ViewportCommand::Minimized(true)),
        (
            if is_maximized { restore } else { maximize },
            ViewportCommand::Maximized(!is_maximized),
        ),
        (close, ViewportCommand::Close),
    ];
    let width = BUTTON * 3.0;
    let at = pos2(window.right() - width - 8.0, window.top() + 4.0);
    let area = Area::new(Id::unique("buttons")).order(Order::Tooltip);
    area.fixed_pos(at).show(ctx, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.horizontal(|ui| {
            for (shape, command) in shapes {
                let size = vec2(BUTTON, BUTTON - 2.0);
                let (rect, response) = ui.allocate_exact_size(size, Sense::click());
                let is_lit = response.hovered() || response.has_focus();
                let color = match (is_lit, &command) {
                    (false, _) => style::SOFT,
                    (true, ViewportCommand::Close) => style::WARNING,
                    (true, _) => style::TEXT,
                };
                if is_lit {
                    ui.painter().rect_filled(rect.shrink(2.0), 8.0, style::LINE);
                }
                shape(ui.painter(), rect.center(), Stroke::new(1.5, color));
                if response.clicked() {
                    ctx.send_viewport_cmd(command);
                }
            }
        });
    });
}

fn minimize(painter: &Painter, center: Pos2, line: Stroke) {
    let half = vec2(5.0, 0.0);
    painter.line_segment([center - half, center + half], line);
}

fn maximize(painter: &Painter, center: Pos2, line: Stroke) {
    let square = Rect::from_center_size(center, vec2(10.0, 10.0));
    painter.rect_stroke(square, 2.0, line, StrokeKind::Middle);
}

fn restore(painter: &Painter, center: Pos2, line: Stroke) {
    let square = Rect::from_center_size(center, vec2(8.0, 8.0));
    let behind = square.translate(vec2(1.5, -1.5));
    painter.rect_stroke(behind, 2.0, line, StrokeKind::Middle);
    let front = square.translate(vec2(-1.5, 1.5));
    painter.rect(front, 2.0, style::BACKGROUND, line, StrokeKind::Middle);
}

fn close(painter: &Painter, center: Pos2, line: Stroke) {
    for half in [vec2(4.5, 4.5), vec2(4.5, -4.5)] {
        painter.line_segment([center - half, center + half], line);
    }
}

/// Lets the player change the size at the edges. Tells whether the pointer is
/// at one.
fn resize(ctx: &Context, window: Rect) -> bool {
    let (pointer, is_pressed) =
        ctx.input(|input| (input.pointer.hover_pos(), input.pointer.primary_pressed()));
    let is_free = !ctx.input(|input| input.pointer.is_decidedly_dragging());
    let edge = pointer
        .filter(|_| is_free)
        .and_then(|at| edge_at(window, at));
    let Some((direction, cursor)) = edge else {
        return false;
    };
    ctx.set_cursor_icon(cursor);
    if is_pressed {
        hand_over(ctx, ViewportCommand::BeginResize(direction));
    }
    true
}

fn edge_at(window: Rect, at: Pos2) -> Option<(ResizeDirection, CursorIcon)> {
    if !window.contains(at) || window.shrink(EDGE).contains(at) {
        return None;
    }
    let is_near = |distance: f32| distance < CORNER;
    let (north, south) = (at.y - window.top(), window.bottom() - at.y);
    let (west, east) = (at.x - window.left(), window.right() - at.x);
    Some(
        match (is_near(north), is_near(south), is_near(west), is_near(east)) {
            (true, _, true, _) => (ResizeDirection::NorthWest, CursorIcon::ResizeNorthWest),
            (true, _, _, true) => (ResizeDirection::NorthEast, CursorIcon::ResizeNorthEast),
            (_, true, true, _) => (ResizeDirection::SouthWest, CursorIcon::ResizeSouthWest),
            (_, true, _, true) => (ResizeDirection::SouthEast, CursorIcon::ResizeSouthEast),
            (true, ..) => (ResizeDirection::North, CursorIcon::ResizeNorth),
            (_, true, ..) => (ResizeDirection::South, CursorIcon::ResizeSouth),
            (_, _, true, _) => (ResizeDirection::West, CursorIcon::ResizeWest),
            _ => (ResizeDirection::East, CursorIcon::ResizeEast),
        },
    )
}

/// Turns the pointer into a hand over all that can be clicked, whatever it is.
/// What has a pointer of its own, such as text fields, keeps it.
fn point_out(ctx: &Context) {
    if ctx.output(|output| output.cursor_icon) != CursorIcon::Default {
        return;
    }
    let hovered: Vec<Id> =
        ctx.interaction_snapshot(|snapshot| snapshot.hovered.iter().copied().collect());
    let can_click = hovered
        .into_iter()
        .filter(|id| *id != Id::unique("bar"))
        .filter_map(|id| ctx.read_response(id))
        .any(|response| response.enabled() && response.sense.senses_click());
    if can_click {
        ctx.set_cursor_icon(CursorIcon::PointingHand);
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Event, Modifiers, PointerButton, RawInput};

    use super::*;

    /// Presses at a place and moves a little, and never tells of letting go.
    /// Gives what was asked of the system, and whether the button seems down.
    #[cfg(not(target_os = "macos"))]
    fn drag_from(at: Pos2) -> (Vec<ViewportCommand>, bool) {
        let ctx = Context::default();
        let press = Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        };
        let moved = |x| Event::PointerMoved(at + vec2(x, 0.0));
        let mut asked = Vec::new();
        for events in [vec![moved(0.0)], vec![press], vec![moved(20.0)], vec![]] {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))),
                events,
                ..RawInput::default()
            };
            let mut output = ctx.run_ui(input, |ui| show(ui, |_| {}));
            output.textures_delta.clear();
            for window in output.viewport_output.values_mut() {
                asked.append(&mut window.commands);
            }
        }
        (asked, ctx.input(|input| input.pointer.any_down()))
    }

    #[test]
    #[cfg(not(target_os = "macos"))]
    fn the_pointer_is_free_once_the_system_moves_the_window() {
        let (asked, is_down) = drag_from(pos2(300.0, 20.0));
        assert!(asked.contains(&ViewportCommand::StartDrag));
        assert!(!is_down);
        let (asked, is_down) = drag_from(pos2(798.0, 300.0));
        let east = ViewportCommand::BeginResize(ResizeDirection::East);
        assert!(asked.contains(&east));
        assert!(!is_down);
    }

    #[test]
    fn edges_are_found_where_the_pointer_is() {
        let window = Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0));
        let edge = |x, y| edge_at(window, pos2(x, y)).map(|(direction, _)| direction);
        assert_eq!(edge(400.0, 300.0), None);
        assert_eq!(edge(400.0, 2.0), Some(ResizeDirection::North));
        assert_eq!(edge(798.0, 300.0), Some(ResizeDirection::East));
        assert_eq!(edge(10.0, 597.0), Some(ResizeDirection::SouthWest));
        assert_eq!(edge(798.0, 10.0), Some(ResizeDirection::NorthEast));
        // Near a corner, but not at the edge.
        assert_eq!(edge(10.0, 10.0), None);
        assert_eq!(edge(900.0, 300.0), None);
    }
}
