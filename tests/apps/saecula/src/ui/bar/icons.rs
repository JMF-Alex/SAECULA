use super::*;

#[test]
fn every_icon_paints_inside_its_square() {
    let icons = [
        Icon::Civ(0xB0753A),
        Icon::Age,
        Icon::Food,
        Icon::Wood,
        Icon::Stone,
        Icon::Gold,
        Icon::Iron,
        Icon::Units,
    ];
    for i in icons {
        let ctx = egui::Context::default();
        let mut rect = Rect::NOTHING;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| rect = icon(ui, i).rect);
        out.textures_delta.clear(); // no renderer here to apply the font atlas
        let shapes: Vec<_> = out.shapes.iter().filter(|s| s.clip_rect.is_positive()).collect();
        assert!(shapes.len() >= 2, "{i:?} paints {} shapes", shapes.len());
        for s in shapes {
            let b = s.shape.visual_bounding_rect();
            assert!(rect.expand(1.5).contains_rect(b), "{i:?}: {b:?} outside {rect:?}");
        }
    }
}
