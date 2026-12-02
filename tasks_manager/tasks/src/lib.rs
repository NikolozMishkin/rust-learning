pub use core_data_utility::Task;

pub fn create_task(title: &str) -> Task {
    Task::new(title)
}

pub fn complete_task(task: &mut Task) {
    task.mark_completed();
}
