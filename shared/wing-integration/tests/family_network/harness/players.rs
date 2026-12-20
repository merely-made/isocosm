use super::*;

impl Harness {
    pub async fn use_ordinary_player(&mut self, identity: u8) {
        self.player = Some(identity);
        if self.players.contains_key(&identity) {
            return;
        }
        let player = Arc::new(
            mount(identity, IrohOverlay::builder())
                .await
                .expect("ordinary player's projection transport"),
        );
        assert_ne!(player.local_peer_id(), self.guest.local_peer_id());
        player
            .add_peer(self.owner.endpoint_addr().await.unwrap())
            .await
            .unwrap();
        self.players.insert(identity, player);
    }

    pub(super) fn projection_player(&self) -> (&Arc<IrohOverlay>, u8) {
        match self.player {
            Some(key) => (&self.players[&key], key),
            None => (&self.guest, self.seed.wrapping_add(3)),
        }
    }
}
