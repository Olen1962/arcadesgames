//! # impact_audio.rs
//! Efeitos sonoros específicos do jogo Impact!.
//! Mantém os sons do jogo separados do motor genérico de reprodução em audio.rs.

use crate::audio::Beeper;

/// Conjunto de efeitos sonoros utilizados pelo jogo Impact!.
pub struct ImpactAudio {
    beeper: Beeper,
}

impl ImpactAudio {
    pub fn novo() -> Self {
        Self {
            beeper: Beeper::novo(),
        }
    }

    /// Som do lançamento da bola.
    pub fn bip_lancar_bola(&self) {
        self.beeper.bip(440.0, 0.06, 0.15);
    }

    /// Som de colisão com tijolo ou inimigo.
    pub fn bip_colisao_tijolo(&self) {
        self.beeper.bip(880.0, 0.04, 0.10);
    }

    /// Som de colisão com a raquete.
    pub fn bip_colisao_paddle(&self) {
        self.beeper.bip(220.0, 0.05, 0.12);
    }

    /// Som de recolha ou libertação de power-up.
    pub fn bip_powerup(&self) {
        self.beeper.bip(660.0, 0.10, 0.15);
    }

    /// Som de perda de vida ou penalização.
    pub fn bip_vida_perdida(&self) {
        self.beeper.bip(150.0, 0.30, 0.20);
    }

    /// Sequência sonora de fim de jogo.
    pub fn bip_fim_jogo(&self) {
        self.beeper.bip(200.0, 0.15, 0.20);
        self.beeper.bip(100.0, 0.40, 0.25);
    }

    /// Sequência sonora de conclusão de nível.
    pub fn bip_nivel_completo(&self) {
        self.beeper.bip(523.25, 0.12, 0.15);
        self.beeper.bip(659.25, 0.12, 0.15);
    }
}

impl Default for ImpactAudio {
    fn default() -> Self {
        Self::novo()
    }
}
