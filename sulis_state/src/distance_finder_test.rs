#[cfg(test)]
mod tests {
    use super::*;

    struct MockLocatable {
        pos: (f32, f32),
        size: (f32, f32),
    }

    impl Locatable for MockLocatable {
        fn pos(&self) -> (f32, f32) {
            self.pos
        }
        fn size(&self) -> (f32, f32) {
            self.size
        }
    }

    #[test]
    fn test_is_within_performance() {
        let parent = MockLocatable { pos: (0.0, 0.0), size: (1.0, 1.0) };
        let target = MockLocatable { pos: (10.0, 10.0), size: (1.0, 1.0) };
        let max_dist = 20.0;

        // Warmup
        for _ in 0..1000 {
            let _ = is_within(&parent, &target, max_dist);
        }

        let start = std::time::Instant::now();
        for _ in 0..1_000_000 {
            let _ = is_within(&parent, &target, max_dist);
        }
        let duration = start.elapsed();
        println!("is_within took: {:?}", duration);
    }
}
