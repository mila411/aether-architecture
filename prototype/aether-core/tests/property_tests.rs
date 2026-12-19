use aether_core::{Channel, Wave};
use proptest::prelude::*;

proptest! {
    #[test]
    fn channel_matching_symmetry(base in "[a-z]{1,6}") {
        let channel = Channel::new(format!("{}.created", base));
        let pattern = Channel::new(format!("{}.*", base));
        prop_assert!(channel.matches(&pattern));
    }

    #[test]
    fn wave_schema_is_compatible(payload in "[a-zA-Z0-9]{0,32}") {
        let wave = Wave::new("test.channel", serde_json::json!({"payload": payload}));
        prop_assert!(wave.is_compatible());
    }
}

proptest! {
    #[test]
    fn propagation_cannot_increase_amplitude(amplitude in 0.0_f64..=1.0, hops in 1..100_u32) {
        let mut wave = Wave::builder("test").amplitude(amplitude).build();
        for _ in 0..hops {
            let before = wave.amplitude().value();
            wave.propagate();
            prop_assert!((0.0..=before).contains(&wave.amplitude().value()));
            prop_assert!((0.0..std::f64::consts::TAU).contains(&wave.phase()));
        }
    }

    #[test]
    fn phase_cancellation_is_independent_of_phase_origin(phase in -100.0_f64..100.0, strength in 0.1_f64..=1.0) {
        use aether_core::{Interference, PhysicsEngine};
        let first = Wave::builder("test").amplitude(strength).phase(phase).build();
        let second = Wave::builder("test").amplitude(strength).phase(phase + std::f64::consts::PI).build();
        match PhysicsEngine::calculate_interference(&first, &second) {
            Interference::Destructive { amplitude } => prop_assert!(amplitude.value() < 1e-12),
            _ => prop_assert!(false),
        }
    }
}
