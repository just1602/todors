use proptest::prelude::*;
use todors::tasks::list::TaskListTrait;

use super::strategies::urgency_task;

proptest! {
    #[test]
    fn urgency_sort_is_stable_and_ordered(
        generated in prop::collection::vec(urgency_task(), 0..25)
    ) {
        let original: Vec<(usize, i32)> = generated
            .iter()
            .map(|task| (task.id, task.compute_urgency()))
            .collect();
        let mut expected = original.clone();
        expected.sort_by_key(|&(_, urgency)| std::cmp::Reverse(urgency));

        let mut tasks = generated;
        tasks.sort_by_urgency();
        let actual: Vec<(usize, i32)> = tasks
            .iter()
            .map(|task| (task.id, task.compute_urgency()))
            .collect();

        prop_assert_eq!(actual, expected);
    }
}
