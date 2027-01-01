//! Bar layout in logical pixels: dock strip, three rows (left, centre, right)
//! and drag-reorder targets. Shared by the bar view and the settings preview.

/// Space the bar reserves on a screen edge, logical pixels.
pub const BAR_HEIGHT: f32 = 58.0;
/// Gap between the screen edge and the glass dock.
pub const DOCK_GAP: f32 = 6.0;
/// Inner padding of the dock at its left and right end.
pub const DOCK_PAD: f32 = 10.0;
/// Gap between two islands in one row.
pub const ISLAND_GAP: f32 = 6.0;
/// Corner radius of an island.
pub const ISLAND_RADIUS: f32 = 16.0;
/// Width of the centre pill at rest.
pub const PILL_WIDTH: f32 = 46.0;
/// Height of the centre pill at rest.
pub const PILL_HEIGHT: f32 = 34.0;

/// Which row an island belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Row {
    Left,
    Center,
    Right,
}

/// The islands the bar knows. Their order in a row is the order on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IslandId {
    Start,
    Apps,
    Timer,
    Tray,
    Stats,
    Clock,
    ShowDesktop,
    Pill,
}

/// Height of an island inside the dock, logical pixels.
pub const ISLAND_HEIGHT: f32 = 34.0;

/// One placed island inside the dock, logical pixels from the dock's top-left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub id: IslandId,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Place islands in the three rows of a dock. `items` gives each island's id,
/// row and width; the height is `ISLAND_HEIGHT` and every island sits centred
/// vertically. Islands keep their order inside a row.
pub fn place_islands(dock_w: f32, dock_h: f32, items: &[(IslandId, Row, f32)], scale: f32) -> Vec<Placement> {
    let h = ISLAND_HEIGHT * scale;
    let y = ((dock_h - h) / 2.0).max(0.0);
    let mut out = Vec::with_capacity(items.len());
    for row in [Row::Left, Row::Center, Row::Right] {
        let row_items: Vec<&(IslandId, Row, f32)> = items.iter().filter(|(_, r, _)| *r == row).collect();
        if row_items.is_empty() {
            continue;
        }
        let widths: Vec<f32> = row_items.iter().map(|(_, _, w)| *w * scale).collect();
        let group_w = row_width(&widths, scale);
        let start = group_x(dock_w, group_w, row, scale);
        for (i, (px, pw)) in row_islands(start, &widths, scale).into_iter().enumerate() {
            out.push(Placement { id: row_items[i].0, x: px, y, w: pw, h });
        }
    }
    out
}

/// Move an item to the gap a drag points at. `gap` is 0..=len (0 = before the
/// first, len = after the last). Returns the item's new index.
pub fn apply_drag<T: Copy>(order: &mut Vec<T>, from: usize, gap: usize) -> usize {
    if from >= order.len() {
        return from;
    }
    let item = order.remove(from);
    // A gap after the dragged item shifts left by one once it is removed.
    let to = if gap > from { gap - 1 } else { gap };
    let to = to.min(order.len());
    order.insert(to, item);
    to
}

/// The glass dock rectangle inside the reserved strip of a bottom bar:
/// `(x, y, width, height)` in logical pixels relative to the strip.
pub fn dock_rect(x: f32, strip_y: f32, strip_w: f32, strip_h: f32, scale: f32) -> (f32, f32, f32, f32) {
    let gap = DOCK_GAP * scale;
    let w = (strip_w - 2.0 * gap).max(0.0);
    let h = (strip_h - gap).max(0.0);
    (x + gap, strip_y + gap * 0.5, w, h)
}

/// Width of one row: padding around the islands plus the gaps between them.
pub fn row_width(widths: &[f32], scale: f32) -> f32 {
    let n = widths.len() as f32;
    if n == 0.0 {
        0.0
    } else {
        widths.iter().sum::<f32>() + (n - 1.0) * ISLAND_GAP * scale
    }
}

/// Horizontal start of a group inside a dock of `dock_w` logical pixels.
pub fn group_x(dock_w: f32, group_w: f32, row: Row, scale: f32) -> f32 {
    let pad = DOCK_PAD * scale;
    match row {
        Row::Left => pad,
        Row::Center => ((dock_w - group_w) / 2.0).max(pad),
        Row::Right => (dock_w - pad - group_w).max(pad),
    }
}

/// Place islands in one row, left to right. Returns `(x, width)` for each.
pub fn row_islands(start_x: f32, widths: &[f32], scale: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::with_capacity(widths.len());
    let mut x = start_x;
    for &w in widths {
        out.push((x, w));
        x += w + ISLAND_GAP * scale;
    }
    out
}

/// Which gap a dragged island goes to, from the item centres and the pointer x.
/// Returns an index 0..=len (0 = before the first, len = after the last).
pub fn drop_index(centers: &[f32], pointer_x: f32) -> usize {
    centers.iter().filter(|&&c| c < pointer_x).count()
}

/// True when the pointer is close enough to the screen edge to show a bar that
/// hides by itself. `edge_gap` is the distance from the edge.
pub fn at_edge(pointer_y: f32, screen_top: f32, screen_bottom: f32, edge_bottom: bool, edge_gap: f32) -> bool {
    if edge_bottom {
        pointer_y >= screen_bottom - edge_gap
    } else {
        pointer_y <= screen_top + edge_gap
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Row::{Center, Left, Right};

    #[test]
    fn row_width_adds_gaps() {
        assert_eq!(row_width(&[], 1.0), 0.0);
        assert_eq!(row_width(&[40.0], 1.0), 40.0);
        assert_eq!(row_width(&[40.0, 60.0], 1.0), 100.0 + ISLAND_GAP);
        assert_eq!(row_width(&[40.0, 60.0], 2.0), 100.0 + 2.0 * ISLAND_GAP);
    }

    #[test]
    fn groups_sit_left_centre_right() {
        let dock = 400.0;
        assert_eq!(group_x(dock, 80.0, Left, 1.0), DOCK_PAD);
        assert_eq!(group_x(dock, 80.0, Center, 1.0), 160.0);
        assert_eq!(group_x(dock, 80.0, Right, 1.0), 400.0 - DOCK_PAD - 80.0);
    }

    #[test]
    fn centred_group_never_leaves_the_dock() {
        // A group wider than the dock stays at the left padding instead of going negative.
        assert_eq!(group_x(200.0, 300.0, Center, 1.0), DOCK_PAD);
    }

    #[test]
    fn islands_flow_with_gaps() {
        let r = row_islands(10.0, &[30.0, 50.0, 20.0], 1.0);
        assert_eq!(
            r,
            vec![(10.0, 30.0), (10.0 + 30.0 + ISLAND_GAP, 50.0), (10.0 + 80.0 + 2.0 * ISLAND_GAP, 20.0)]
        );
    }

    #[test]
    fn drop_index_is_nearest_gap() {
        let centers = [50.0, 120.0, 200.0];
        assert_eq!(drop_index(&centers, 10.0), 0);
        assert_eq!(drop_index(&centers, 80.0), 1);
        assert_eq!(drop_index(&centers, 150.0), 2);
        assert_eq!(drop_index(&centers, 500.0), 3);
    }

    #[test]
    fn edge_detection_for_bottom_and_top() {
        assert!(at_edge(1075.0, 0.0, 1080.0, true, 8.0));
        assert!(!at_edge(900.0, 0.0, 1080.0, true, 8.0));
        assert!(at_edge(2.0, 0.0, 1080.0, false, 8.0));
        assert!(!at_edge(100.0, 0.0, 1080.0, false, 8.0));
    }

    #[test]
    fn islands_go_to_their_rows_and_stay_inside() {
        use IslandId::*;
        let items = [
            (Start, Left, 36.0),
            (Apps, Left, 120.0),
            (Pill, Center, 46.0),
            (Tray, Right, 90.0),
            (Clock, Right, 80.0),
        ];
        let p = place_islands(800.0, 52.0, &items, 1.0);
        let find = |id: IslandId| p.iter().find(|q| q.id == id).unwrap();
        assert_eq!(find(Start).x, DOCK_PAD);
        assert_eq!(find(Apps).x, DOCK_PAD + 36.0 + ISLAND_GAP);
        let pill = find(Pill);
        assert!((pill.x + pill.w / 2.0 - 400.0).abs() < 0.01, "pill is centred");
        let clock = find(Clock);
        assert!((clock.x + clock.w - (800.0 - DOCK_PAD)).abs() < 0.01, "right row ends at the right padding");
        assert!(find(Tray).x + find(Tray).w < clock.x, "row order kept, no overlap");
        for q in &p {
            assert_eq!(q.h, ISLAND_HEIGHT);
            assert!(q.x >= 0.0 && q.x + q.w <= 800.0, "{q:?} inside the dock");
            assert!(q.y >= 0.0 && q.y + q.h <= 52.0);
        }
    }

    #[test]
    fn islands_scale_with_the_screen() {
        use IslandId::*;
        let items = [(Start, Left, 36.0), (Pill, Center, 46.0)];
        let a = place_islands(800.0, 52.0, &items, 1.0);
        let b = place_islands(1600.0, 104.0, &items, 2.0);
        for (p, q) in a.iter().zip(b.iter()) {
            assert_eq!(p.id, q.id);
            assert!((q.x - p.x * 2.0).abs() < 0.01, "x doubles: {p:?} -> {q:?}");
            assert!((q.w - p.w * 2.0).abs() < 0.01);
            assert!((q.h - p.h * 2.0).abs() < 0.01);
        }
    }

    #[test]
    fn drag_reorders_forward_and_back() {
        use IslandId::*;
        let mut order = vec![Start, Apps, Stats, Clock];
        // Drag Apps to the end (gap index 4).
        assert_eq!(apply_drag(&mut order, 1, 4), 3);
        assert_eq!(order, vec![Start, Stats, Clock, Apps]);
        // Drag Clock (index 2) to before Start (gap 0).
        assert_eq!(apply_drag(&mut order, 2, 0), 0);
        assert_eq!(order, vec![Clock, Start, Stats, Apps]);
        // Dragging onto its own gap changes nothing.
        assert_eq!(apply_drag(&mut order, 1, 1), 1);
        assert_eq!(order, vec![Clock, Start, Stats, Apps]);
        assert_eq!(apply_drag(&mut order, 1, 2), 1, "gap right after itself");
        assert_eq!(order, vec![Clock, Start, Stats, Apps]);
        // Out-of-range index is ignored.
        assert_eq!(apply_drag(&mut order, 99, 0), 99);
    }

    #[test]
    fn dock_rect_stays_inside_strip() {
        let (x, y, w, h) = dock_rect(0.0, 1022.0, 1920.0, 58.0, 1.0);
        assert_eq!(x, DOCK_GAP);
        assert!(y >= 1022.0);
        assert!((x + w - (1920.0 - DOCK_GAP)).abs() < 0.01);
        assert!(y + h <= 1022.0 + 58.0);
    }
}
