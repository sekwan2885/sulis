#[cfg(test)]
mod tests {
    use crate::area::{Destination, LocationChecker, PathFinder};

    struct MockChecker {
        passable: Vec<bool>,
        width: i32,
    }

    impl MockChecker {
        fn new(width: i32, height: i32) -> MockChecker {
            MockChecker {
                passable: vec![true; (width * height) as usize],
                width,
            }
        }

        #[allow(dead_code)]
        fn set_impassable(&mut self, x: i32, y: i32) {
            let index = (y * self.width + x) as usize;
            self.passable[index] = false;
        }
    }

    impl LocationChecker for MockChecker {
        fn passable(&self, x: i32, y: i32) -> bool {
            let index = (y * self.width + x) as usize;
            if index >= self.passable.len() {
                return false;
            }
            self.passable[index]
        }
    }

    #[test]
    fn test_path_find_simple() {
        let width = 100;
        let height = 100;
        let mut finder = PathFinder::new(width, height);
        let checker = MockChecker::new(width, height);

        // Path from (0,0) to (10, 10)
        let dest = Destination::with_defaults(10.0, 10.0);
        let path = finder.find(&checker, 0, 0, dest);

        assert!(path.is_some());
        let p = path.unwrap();
        assert!(!p.is_empty());
        assert_eq!(p.last().unwrap().x, 10);
        assert_eq!(p.last().unwrap().y, 10);
    }

    #[test]
    fn test_no_wrapping() {
        let width = 10;
        let height = 10;
        let mut finder = PathFinder::new(width, height);
        let checker = MockChecker::new(width, height);

        // From (0, 1) -> index 10
        // Try to go to (9, 0) -> index 9
        // This should NOT be possible in one step (distance 1).
        // It should take a long path around.
        let dest = Destination::with_defaults(9.0, 0.0);
        let path = finder.find(&checker, 0, 1, dest);

        assert!(path.is_some());
        let p = path.unwrap();

        // If it wrapped, path length would be small (start + end = 2 points).
        // If it walks normally, it's roughly 10 steps.
        assert!(p.len() > 2, "Path length {} implies wrapping occurred", p.len());
    }

    #[test]
    fn test_top_row_boundary() {
        let width = 10;
        let height = 10;
        let mut finder = PathFinder::new(width, height);
        let checker = MockChecker::new(width, height);

        // From (0, 1) -> index 10
        // To (0, 0) -> index 0.
        // Should be 1 step up.
        let dest = Destination::with_defaults(0.0, 0.0);
        let path = finder.find(&checker, 0, 1, dest);

        assert!(path.is_some(), "Should find path to (0,0)");
        let p = path.unwrap();
        assert_eq!(p.last().unwrap().x, 0);
        assert_eq!(p.last().unwrap().y, 0);
    }

    #[test]
    #[ignore]
    fn benchmark_large_path() {
        let width = 200;
        let height = 200;
        let mut finder = PathFinder::new(width, height);
        let checker = MockChecker::new(width, height);

        let dest = Destination::with_defaults(190.0, 190.0);

        let start = std::time::Instant::now();
        for _ in 0..50 {
            finder.find(&checker, 0, 0, dest);
        }
        let elapsed = start.elapsed();
        println!("50 long paths took {:?}", elapsed);
    }
}
