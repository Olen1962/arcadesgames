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

    /// Melodia descendente de derrota (Game Over).
    pub fn bip_fim_jogo(&self) {
        for (frequencia, duracao) in [
            (392.0, 0.18), (330.0, 0.18), (262.0, 0.24),
            (196.0, 0.30), (130.8, 0.55),
        ] {
            self.beeper.bip(frequencia, duracao, 0.22);
        }
    }

    /// Melodia ascendente de sucesso ao concluir um nível.
    pub fn bip_nivel_completo(&self) {
        for (frequencia, duracao) in [
            (523.25, 0.14), (659.25, 0.14), (783.99, 0.14),
            (1046.5, 0.22), (783.99, 0.12), (1046.5, 0.38),
        ] {
            self.beeper.bip(frequencia, duracao, 0.20);
        }
    }
}

impl Default for ImpactAudio {
    fn default() -> Self {
        Self::novo()
    }
}
