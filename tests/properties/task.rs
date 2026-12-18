use proptest::prelude::*;
use todors::tasks::task::Task;

use super::strategies::{arbitrary_line, arbitrary_text, valid_task};

proptest! {
    #[test]
    fn arbitrary_text_never_panics(input in arbitrary_text()) {
        if let Ok(task) = Task::from_str(7, &input) {
            prop_assert_eq!(task.id, 7);
            prop_assert!(!task.subject.is_empty());
        }
    }

    #[test]
    fn arbitrary_lines_never_panics(line in arbitrary_line()) {
        if let Ok(task) = Task::from_str(7, &line) { prop_assert!(!task.subject.is_empty()) }
    }

    #[test]
    fn canonical_task_round_trips_through_display_and_parse(task in valid_task()) {
        let line = task.to_string();
        let result = Task::from_str(1, &line);
        prop_assert!(result.is_ok(), "failed to parse generated line: {line}");
        let parsed = result.unwrap();

        prop_assert_eq!(parsed.subject, task.subject);
        prop_assert_eq!(parsed.priority, task.priority);
        prop_assert_eq!(parsed.created_at, task.created_at);
        prop_assert_eq!(parsed.due_date, task.due_date);
        prop_assert_eq!(parsed.contexts, task.contexts);
        prop_assert_eq!(parsed.projects, task.projects);
        prop_assert_eq!(parsed.hashtags, task.hashtags);
        prop_assert_eq!(parsed.tags, task.tags);
    }

    #[test]
    fn completion_and_undo_restore_the_original_priority(task in valid_task()) {
        let original_priority = task.priority;
        let original_subject = task.subject.clone();
        let mut task = task;

        task.complete();
        prop_assert!(task.completed);

        let line = task.to_string();
        let result = Task::from_str(1, &line);
        prop_assert!(result.is_ok(), "failed to parse completed task: {line}");
        let mut parsed = result.unwrap();

        parsed.undo();

        prop_assert_eq!(parsed.subject, original_subject);
        prop_assert_eq!(parsed.priority, original_priority);
        prop_assert!(!parsed.completed);
        prop_assert!(!parsed.tags.contains_key("pri"));
    }
}
