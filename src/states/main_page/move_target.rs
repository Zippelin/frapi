/// Request move target - used when need to transfer request between collections
#[derive(Debug, Clone)]
pub struct RequestMoveTarget {
    target: Vec<Option<usize>>,
}

impl RequestMoveTarget {
    pub fn new() -> Self {
        Self { target: vec![] }
    }

    pub fn move_planned(&self) -> bool {
        self.target.len() > 0
    }

    pub fn take(&mut self) -> Option<usize> {
        self.target.remove(0)
    }

    pub fn add(&mut self, target: Option<usize>) {
        self.target.push(target);
    }
}
