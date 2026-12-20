use cosmograph::rules::GraftReceipt;

pub fn compatibility_words(receipt: &GraftReceipt) -> String {
    let requested = receipt.incoming_mg.saturating_add(receipt.retained_mg);
    let mut words = format!(
        "{} / {} mg allowance ({} mg remaining); {} mg extra reserve cost",
        requested,
        receipt.effective_allowance_mg,
        receipt.effective_allowance_mg.saturating_sub(requested),
        receipt.penalty_mg,
    );
    for condition in &receipt.applied {
        words.push_str(&format!("; raised by {condition}"));
    }
    words
}
