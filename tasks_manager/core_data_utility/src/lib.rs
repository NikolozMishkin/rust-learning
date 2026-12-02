pub struct Task {
    pub title: String,
    pub completed: bool,
}

impl Task {
    pub fn new(title: &str) -> Self {
        Task {
            title: title.to_string(),
            completed: false,
        }
    }

    pub fn mark_completed(&mut self) {
        self.completed = true;
    }

    pub fn status(&self) -> &str {
        if self.completed {
            "Completed"
        } else {
            "Pending"
        }
    }
}
