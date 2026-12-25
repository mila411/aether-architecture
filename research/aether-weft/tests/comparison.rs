use aether_weft::{
    reading::{sign_word, visits},
    Material::{Clasp, Compare},
};

#[test]
fn all_fresh_histories_have_the_same_brightness_and_an_unbiased_one_place_reader() {
    for law in [Clasp, Compare] {
        for n in [3, 7, 16] {
            for (i, r) in visits(n, 10, law).unwrap().iter().enumerate() {
                assert_eq!(r.total, 4 << i);
                assert_eq!(2 * r.positive, r.total);
                assert_eq!(r.unmarked, 0);
                assert_eq!(r.trapped, if law == Clasp { 0 } else { r.total - 4 });
                assert_eq!(r.charged2, 10 * r.total);
            }
        }
    }
}

#[test]
fn the_physical_eye_remembers_the_first_equal_pair_and_cannot_reset_it() {
    for v in 0..32 {
        let signs = (0..5)
            .map(|k| if v >> k & 1 == 0 { -1 } else { 1 })
            .collect::<Vec<_>>();
        let path = sign_word(5, &signs).unwrap();
        for (i, (s, x)) in path.iter().enumerate() {
            assert_eq!(x.light()[1], i32::from(*s));
            assert_eq!(
                x.sites()[1].pocket().parallel(),
                signs[..=i].windows(2).any(|w| w[0] == w[1])
            );
        }
    }
    assert!(sign_word(5, &[-128]).is_err());
}
