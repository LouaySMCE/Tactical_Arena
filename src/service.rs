//! Exercice 5 : pont asynchrone entre le moteur et l'interface HTTP.
use crate::{ai, model::*};
use serde::Serialize;
use std::sync::Arc;
use tokio::sync::{Mutex, Semaphore};
#[derive(Clone)]
pub struct Shared {
    pub session: Arc<Mutex<Session>>,
    pub ai_slot: Arc<Semaphore>,
}
pub struct Session {
    pub game: Game,
    pub revision: u64,
}
#[derive(Serialize)]
pub struct View {
    pub game: Game,
    pub legal: Vec<Action>,
    pub revision: u64,
}
impl Session {
    pub fn view(&self) -> View {
        View {
            game: self.game.clone(),
            legal: self.game.legal_actions(),
            revision: self.revision,
        }
    }
    pub fn replace(&mut self, game: Game) {
        self.game = game;
        self.revision += 1;
    }
}
impl Shared {
    pub fn new(game: Game) -> Self {
        Self {
            session: Arc::new(Mutex::new(Session { game, revision: 0 })),
            ai_slot: Arc::new(Semaphore::new(1)),
        }
    }
    /// Validation serveur commune aux deux camps humains.
    pub async fn human_turn(&self, expected: u64, action: Action) -> Result<View, String> {
        let mut s = self.session.lock().await;
        if s.revision != expected
            || s.game.controllers[s.game.turn.index()].is_ai()
            || s.game.outcome != Outcome::Playing
        {
            return Err("Tour humain obsolète ou non autorisé".into());
        }
        s.game.apply_action(action).map_err(|e| e.to_string())?;
        s.revision += 1;
        Ok(s.view())
    }
    /// Tour de l'IA, en trois étapes pour ne jamais bloquer le serveur.
    pub async fn ai_turn(&self, expected: u64) -> Result<View, String> {
        // Une seule recherche à la fois. Le permis est gardé jusqu'à la fin
        let _permit = match self.ai_slot.try_acquire() {
            Ok(permit) => permit,
            Err(_) => return Err("L'IA calcule déjà".into()),
        };

        // 1) vérifications sous verrou, puis copie de la partie
        let game = {
            let s = self.session.lock().await;
            if s.revision != expected
                || !s.game.controllers[s.game.turn.index()].is_ai()
                || s.game.outcome != Outcome::Playing
            {
                return Err("Tour IA obsolète ou non autorisé".into());
            }
            s.game.clone()
        }; // le verrou est relâché ici

        // 2) recherche sur la copie, dans un thread réservé au calcul
        let report = tokio::task::spawn_blocking(move || {
            ai::strategy(&game).map(|mut strategy| strategy.analyze(&game))
        })
        .await
        .map_err(|e| e.to_string())?;

        let report = match report {
            Some(report) => report,
            None => return Err("Aucune stratégie IA pour ce camp".into()),
        };
        let action = match report.action {
            Some(action) => action,
            None => return Err("L'IA n'a trouvé aucun coup".into()),
        };

        // 3) reprendre le verrou et vérifier que personne n'a joué entre temps
        let mut s = self.session.lock().await;
        if s.revision != expected {
            return Err("La partie a changé pendant la recherche".into());
        }
        let team = s.game.turn;
        s.game.apply_action(action).map_err(|e| e.to_string())?;
        s.revision += 1;
        s.game.log.push(format!(
            "{} : recherche de profondeur {} terminée.",
            team.label(),
            report.completed_depth
        ));
        Ok(s.view())
    }
}
