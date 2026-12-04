//! Efeitos sonoros do jogo Impact!, com ficheiros WAV externos em assets/.

use crate::audio::Beeper;
use std::time::Duration;

const VOLUME: f32 = 0.65;

pub struct ImpactAudio {
    beeper: Beeper,
}

impl ImpactAudio {
    pub fn novo() -> Self {
        Self { beeper: Beeper::novo() }
    }

    fn efeito(&self, ficheiro: &str, max_ms: u64) {
        let caminho = format!("assets/{}", ficheiro);
        self.beeper.tocar_ficheiro(
            &caminho,
            VOLUME,
            Some(Duration::from_millis(max_ms)),
        );
    }

    /// Disparo / lançamento da bola.
    pub fn bip_lancar_bola(&self) {
        self.efeito("mixkit-space-deploy-whizz-3003.wav", 420);
    }

    /// Impacto da bola num tijolo.
    pub fn bip_colisao_tijolo(&self) {
        self.efeito("mixkit-electro-hit-3203.wav", 150);
    }

    /// Impacto da bola na raquete.
    pub fn bip_colisao_paddle(&self) {
        self.efeito("mixkit-space-shot-whoosh-3001.wav", 180);
    }

    /// Recolha de power-up.
    pub fn bip_powerup(&self) {
        self.efeito("mixkit-space-coin-win-notification-271.wav", 510);
    }

    /// Perda de vida.
    pub fn bip_vida_perdida(&self) {
        self.efeito("mixkit-arcade-space-shooter-dead-notification-272.wav", 940);
    }

    /// Fim do jogo.
    pub fn bip_fim_jogo(&self) {
        self.efeito("mixkit-arcade-fast-game-over-233.wav", 730);
    }

    /// Conclusão de nível.
    pub fn bip_nivel_completo(&self) {
        self.efeito("mixkit-space-coin-win-notification-271.wav", 510);
    }
}

impl Default for ImpactAudio {
    fn default() -> Self { Self::novo() }
}
