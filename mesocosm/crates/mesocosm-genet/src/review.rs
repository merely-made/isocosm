use mesocosm_runtime::{Review, Trend};
use mesocosm_views::Board;

pub fn board_of(
    review: &Review,
    proposed: &[mesocosm_runtime::Proposed],
    trend: &Trend,
    selected: usize,
) -> Board {
    let mut board = Board::of(
        review.tick,
        &review.lineage,
        review.program.as_deref(),
        trend,
    );
    if let Some(mind) = &review.leaning {
        board
            .facts
            .push(("its mind".into(), mesocosm_views::mind_words(mind)));
    }
    board.readings = mesocosm_views::evidence_words(&review.readings, &review.lineage);
    board.rows = review
        .offers
        .iter()
        .enumerate()
        .map(|(index, offer)| {
            let mut row = mesocosm_views::row_words_of(
                offer,
                index == selected,
                review.sheet.as_ref(),
                review.budget,
            );
            if let (Some(had), Some(offered)) = (&review.leaning, &offer.leaning) {
                row.preview = mesocosm_views::mind_change_words(had, offered);
            }
            let mine = proposed.iter().filter(|p| p.offer == index);
            let authored: Vec<String> = mine.map(mesocosm_views::authored_words).collect();
            if !authored.is_empty() {
                row.source = format!("{}; {}", row.source, authored.join("; "));
            }
            row
        })
        .collect();
    board.commit = review
        .offers
        .get(selected)
        .and_then(mesocosm_views::commit_words);
    board
}
