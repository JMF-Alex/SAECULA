use super::*;

#[test]
fn delivers_in_order_with_the_sender_id() {
    let mut ends = Loopback::hub(3);
    ends[2].send(0, b"a");
    ends[1].send(0, b"b");
    assert_eq!(ends[0].recv(), Some((2, b"a".to_vec())));
    assert_eq!(ends[0].recv(), Some((1, b"b".to_vec())));
    assert_eq!(ends[0].recv(), None);
}

#[test]
fn lossy_drops_every_nth_send() {
    let mut ends = Loopback::hub(2);
    let mut lossy = ends.remove(1).lossy(2);
    for b in 0..4u8 {
        lossy.send(0, &[b]);
    }
    let got: Vec<u8> = std::iter::from_fn(|| ends[0].recv()).map(|(_, b)| b[0]).collect();
    assert_eq!(got, vec![0, 2]);
}
