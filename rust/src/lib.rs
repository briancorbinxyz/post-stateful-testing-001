#[derive(Debug, Default)]
pub struct Purchase {
    pub paid: u64,
    pub refunded: u64,
}

impl Purchase {
    pub fn pay(&mut self, gold: u64) {
        self.paid += gold;
    }

    pub fn refund(&mut self, gold: u64) -> bool {
        if gold > self.paid {
            return false;
        }
        self.refunded += gold;
        true
    }
}
