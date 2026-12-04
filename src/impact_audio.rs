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

    /// Toque original de derrota, com ambiente de arcade 8-bit clássico.
    /// Sequência descendente em onda quadrada, terminando num grave prolongado.
    pub fn bip_fim_jogo(&self) {
        for (frequencia, duracao, volume) in [
            (659.25, 0.12, 0.18),
            (622.25, 0.12, 0.18),
            (554.37, 0.16, 0.19),
            (493.88, 0.18, 0.19),
            (440.00, 0.22, 0.20),
            (369.99, 0.24, 0.20),
            (311.13, 0.32, 0.21),
            (196.00, 0.72, 0.22),
        ] {
            self.beeper.bip(frequencia, duracao, volume);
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
