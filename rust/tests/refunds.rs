use proptastic::{Spec, Steps, assume, for_all, integers, spec, steps};
use refunds::Purchase;
use serde::Serialize;

/// A shop that takes payments and refunds of up to `most` gold, and up to four times that in all.
fn shop(most: u64) -> Steps<Purchase> {
    let gold = integers::<u64>().at_least(1).at_most(most);
    steps(Purchase::default)
        .step("pay", gold.clone(), move |purchase, gold| {
            assume(purchase.paid + gold <= most * 4);
            purchase.pay(gold);
        })
        .step("refund", gold, |purchase, gold| {
            purchase.refund(gold);
        })
        .show()
}

/// The shop, with the rule it must keep.
fn honest_shop(most: u64) -> Steps<Purchase> {
    shop(most).invariant("never refund more than was paid", |purchase| {
        purchase.refunded <= purchase.paid
    })
}

/// models/tla/Shop.tla: the shop's state, named as the spec names it.
fn shop_spec() -> Spec<Purchase> {
    #[derive(Serialize)]
    struct Shop {
        paid: u64,
        refunded: u64,
    }
    spec(
        "Shop",
        |purchase: &Purchase| Shop {
            paid: purchase.paid,
            refunded: purchase.refunded,
        },
        |_| true,
    )
}

/// An ordinary property test: one payment, one refund. It can't see the bug.
#[test]
fn one_refund() {
    let gold = integers::<u64>().at_least(1).at_most(100);
    for_all((gold.clone(), gold)).check(|(paid, asked)| {
        let mut purchase = Purchase::default();
        purchase.pay(paid);
        assert_eq!(purchase.refund(asked), asked <= paid);
    });
}

#[test]
fn random_steps() {
    for_all(honest_shop(100)).check();
}

#[test]
fn every_state() {
    for_all(honest_shop(5))
        .omnistatewise(|purchase| (purchase.paid, purchase.refunded))
        .check();
}

#[test]
fn follows_the_spec() {
    for_all(shop(5)).follows(shop_spec());
}

#[test]
fn follows_the_spec_in_every_state() {
    for_all(shop(5))
        .omnistatewise(|purchase| (purchase.paid, purchase.refunded))
        .follows(shop_spec());
}

/// The shop as it should be, in plain Rust: all it needs to know is how much is left to refund.
#[derive(Debug, Default)]
struct Rules {
    left: u64,
}

impl Rules {
    fn pay(&mut self, gold: u64) {
        self.left += gold;
    }

    fn refund(&mut self, gold: u64) -> bool {
        let fits = gold <= self.left;
        if fits {
            self.left -= gold;
        }
        fits
    }
}

/// The real shop beside its rules: each step is taken on both, and they must give one answer.
fn shop_beside_rules(most: u64) -> Steps<(Purchase, Rules)> {
    let gold = integers::<u64>().at_least(1).at_most(most);
    steps(<(Purchase, Rules)>::default)
        .step("pay", gold.clone(), move |(purchase, rules), gold| {
            assume(purchase.paid + gold <= most * 4);
            purchase.pay(gold);
            rules.pay(gold);
        })
        .step("refund", gold, |(purchase, rules), gold| {
            assert_eq!(purchase.refund(gold), rules.refund(gold), "shop, then rules");
        })
        .show()
}

#[test]
fn follows_the_rules() {
    for_all(shop_beside_rules(100)).check();
}

#[test]
fn follows_the_rules_in_every_state() {
    for_all(shop_beside_rules(5))
        .omnistatewise(|(purchase, rules)| (purchase.paid, purchase.refunded, rules.left))
        .check();
}
