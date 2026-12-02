use super::*;

#[test]
fn delay_covers_the_round_trip() {
    assert_eq!(delay_for(0), NET_DELAY);
    assert_eq!(delay_for(140), 2);
    assert_eq!(delay_for(250), 4);
    assert_eq!(delay_for(5000), MAX_DELAY);
}

#[test]
fn rises_at_once_and_falls_slowly() {
    let (mut a, t0) = (Adapter::default(), Instant::now());
    assert_eq!(a.next(2, 300, t0), 4);
    assert_eq!(a.next(4, 20, t0), 4);
    assert_eq!(a.next(4, 20, t0 + Duration::from_secs(2)), 4);
    assert_eq!(a.next(4, 20, t0 + Duration::from_secs(6)), 3);
}

#[test]
fn smoothing_damps_spikes() {
    assert_eq!(smooth(None, 80), 80);
    assert_eq!(smooth(Some(80), 400), 160);
}
