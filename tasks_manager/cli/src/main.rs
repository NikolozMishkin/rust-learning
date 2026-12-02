use tasks::{complete_task, create_task};

use tasks::Task;

fn main() {
    let mut task = create_task("Learn Rust workspaces");
    let new_task = Task::new("title");
    println!("Task '{}' is currently {}", task.title, task.status());
    complete_task(&mut task);
    println!("Task '{}' is now {}", task.title, task.status());
}
