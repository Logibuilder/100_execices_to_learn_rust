// TODO: implement a so-called "Drop bomb": a type that panics when dropped
//  unless a certain operation has been performed on it.
//  You can see the expected API in the tests

pub struct DropBomb {
    diffused: bool
}


impl DropBomb {
    pub fn new() -> Self{
        DropBomb{
            diffused: false
        }
    }

    pub fn defuse(&mut self) {
        self.diffused = true;
    }
}

impl Drop for DropBomb {
    fn drop(&mut self) {
        if !self.diffused {
            panic!("You've been dropped from another thread!");
        }
    }
}