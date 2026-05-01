use zellij_tile::prelude::*;

#[derive(Default)]
struct State {
    sessions: Vec<SessionInfo>,
    pending_payload: Option<String>,
}

register_plugin!(State);

impl State {
    fn execute_cycle(&self, payload: Option<&str>) {
        eprintln!("[CYCLER] --> execute_cycle() called with payload: {:?}", payload);
        
        let len = self.sessions.len();
        if len <= 1 {
            eprintln!("[CYCLER] Aborting cycle: Not enough sessions (Total: {})", len);
            return; 
        }

        let current_idx = self.sessions
            .iter()
            .position(|s| s.is_current_session)
            .unwrap_or(0);
            
        eprintln!("[CYCLER] Current active session index: {}", current_idx);

        let target_idx = match payload.map(|s| s.trim()) {
            Some("next") => (current_idx + 1) % len,
            Some("prev") => (current_idx + len - 1) % len,
            Some(unknown) => {
                eprintln!("[CYCLER] Aborting: Unknown payload '{}'", unknown);
                return;
            }
            None => {
                eprintln!("[CYCLER] Aborting: No payload provided");
                return;
            }
        };

        let target_session_name = self.sessions[target_idx].name.as_str();
        eprintln!("[CYCLER] Calculated target index: {}", target_idx);
        eprintln!("[CYCLER] Sending command to switch to session: '{}'", target_session_name);
        
        switch_session(Some(target_session_name));
    }
}

impl ZellijPlugin for State {
    fn load(&mut self, _configuration: std::collections::BTreeMap<String, String>) {
        eprintln!("[CYCLER] Plugin Loaded! Requesting permissions and subscribing to SessionUpdate...");
        request_permission(&[
            PermissionType::ReadApplicationState,
            PermissionType::ChangeApplicationState,
        ]);
        subscribe(&[EventType::SessionUpdate]);
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::SessionUpdate(session_infos, _) => {
                eprintln!("[CYCLER] <-- Received SessionUpdate from host. Total sessions: {}", session_infos.len());
                
                // Debug print every session the host knows about
                for (i, session) in session_infos.iter().enumerate() {
                    eprintln!("[CYCLER]     Index {}: '{}' (is_current: {})", i, session.name, session.is_current_session);
                }

                self.sessions = session_infos;

                // Check if we were waiting for this data to run a command
                if let Some(payload) = self.pending_payload.take() {
                    eprintln!("[CYCLER] Resolving pending payload now that data is here...");
                    self.execute_cycle(Some(&payload));
                } else {
                    eprintln!("[CYCLER] No pending payload to resolve.");
                }
            }
            _ => (),
        };
        false
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        eprintln!("[CYCLER] <-- Received Pipe command. Name: '{}', Payload: {:?}", pipe_message.name, pipe_message.payload);
        
        if pipe_message.name == "cycle" {
            if self.sessions.is_empty() {
                eprintln!("[CYCLER] RACE CONDITION HIT: self.sessions is empty! Caching payload for later...");
                self.pending_payload = pipe_message.payload;
            } else {
                eprintln!("[CYCLER] State is hydrated. Executing cycle immediately.");
                self.execute_cycle(pipe_message.payload.as_deref());
            }
        }
        false
    }

    fn render(&mut self, _rows: usize, _cols: usize) {}
}
