use super::*;

const PIPELINE: usize = 8;

pub(super) struct Link {
    pub(super) pump: ItemPump<TableStream>,
    pub(super) handle: tokio::runtime::Handle,
    pub(super) next_id: u64,
    pub(super) dirty: bool,
    pub(super) reply_within: Duration,
    pub(super) last_heard: std::time::Instant,
}

impl Link {
    pub(super) fn request(
        &mut self,
        body: CarrierRequestBody,
    ) -> Result<CarrierResponseBody, String> {
        self.request_all(vec![body])?
            .pop()
            .ok_or("the owner sent no answer")?
    }

    pub(super) fn request_all(
        &mut self,
        bodies: Vec<CarrierRequestBody>,
    ) -> Result<Vec<Result<CarrierResponseBody, String>>, String> {
        let mut answers = Vec::with_capacity(bodies.len());
        let mut bodies = bodies.into_iter().peekable();
        while bodies.peek().is_some() {
            let mut asked = std::collections::VecDeque::new();
            for body in bodies.by_ref().take(PIPELINE) {
                let id = self.next_id;
                self.next_id += 1;
                let item = chirograph::wire::encode(&CarrierRequest { id, body })
                    .map_err(|e| e.to_string())?;
                self.handle.block_on(async {
                    tokio::time::timeout(self.reply_within, self.pump.send(&item))
                        .await
                        .map_err(|_| "table response timed out".to_owned())?
                        .map_err(|e| e.to_string())
                })?;
                asked.push_back(id);
            }
            while let Some(id) = asked.pop_front() {
                let answer = self.handle.block_on(async {
                    tokio::time::timeout(self.reply_within, async {
                        loop {
                            let item = self
                                .pump
                                .recv()
                                .await
                                .map_err(|e| e.to_string())?
                                .ok_or("table disconnected")?;
                            match chirograph::wire::decode::<CarrierOutput>(&item)
                                .map_err(|e| e.to_string())?
                            {
                                CarrierOutput::Response(response) if response.id == id => {
                                    return Ok::<_, String>(
                                        response.body.map_err(|failure| failure.message),
                                    );
                                },
                                CarrierOutput::Notice(_) => self.dirty = true,
                                CarrierOutput::Response(_) => {
                                    return Err("the owner answered another request".into());
                                },
                            }
                        }
                    })
                    .await
                    .map_err(|_| "table response timed out".to_owned())?
                })?;
                self.last_heard = std::time::Instant::now();
                answers.push(answer);
            }
        }
        Ok(answers)
    }
}
