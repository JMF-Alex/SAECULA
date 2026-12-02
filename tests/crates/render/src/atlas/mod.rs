use super::*;

#[test]
fn every_frame_is_drawn_and_units_carry_team_colour() {
    for look in Look::ALL {
        for frame in 0..FRAMES as u8 {
            let c = frame_canvas(look, frame);
            assert!(c.opaque() > 40, "{look:?} frame {frame} is nearly empty");
            let team = c.px.iter().flatten().any(|p| matches!(p, Px::Team(_)));
            assert_eq!(
                team,
                !matches!(look, Look::Tree | Look::Bush | Look::Stone | Look::Gold | Look::Iron),
                "{look:?}"
            );
        }
    }
}

#[test]
fn moving_and_acting_frames_differ_from_idle() {
    for look in Look::ALL
        .into_iter()
        .filter(|l| !matches!(l, Look::Tree | Look::Bush | Look::Stone | Look::Gold | Look::Iron))
    {
        let idle = frame_canvas(look, 0).px;
        for frame in 1..FRAMES as u8 {
            assert_ne!(frame_canvas(look, frame).px, idle, "{look:?} frame {frame}");
        }
    }
}

#[test]
fn names_round_trip_and_the_atlas_has_every_cell() {
    assert_eq!(Look::from_name("horse_archer"), Some(Look::HorseArcher));
    assert_eq!(Look::from_name("dragon"), None);
    assert_eq!(pixels().len(), (WIDTH * HEIGHT * 4) as usize);
    assert_eq!(uv(Look::ALL[0], 0), [0.0, 0.0, 0.25, 1.0 / 16.0]);
    assert_eq!(uv(Look::Worker, 5), uv(Look::Worker, 1));
}
