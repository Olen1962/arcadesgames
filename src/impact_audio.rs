//! Efeitos sonoros do jogo Impact!, usando o gestor WAV comum.

use crate::audio::WavAudio;

const FICHEIROS: [&str; 6] = [
    "mixkit-space-deploy-whizz-3003.wav",
    "mixkit-electro-hit-3203.wav",
    "mixkit-space-shot-whoosh-3001.wav",
    "mixkit-space-coin-win-notification-271.wav",
    "mixkit-arcade-space-shooter-dead-notification-272.wav",
    "mixkit-arcade-fast-game-over-233.wav",
];

pub struct ImpactAudio {
    audio: WavAudio,
}

impl ImpactAudio {
    pub fn novo() -> Self {
        Self { audio: WavAudio::novo("Impact!", &FICHEIROS) }
    }

    fn efeito(&self, ficheiro: &str, max_ms: u64) {
        self.audio.tocar(ficheiro, max_ms, 0.65);
    }

    pub fn parar_todos(&self) { self.audio.parar_todos(); }
    pub fn bip_lancar_bola(&self) { self.efeito("mixkit-space-deploy-whizz-3003.wav", 420); }
    pub fn bip_colisao_tijolo(&self) { self.efeito("mixkit-electro-hit-3203.wav", 150); }
    pub fn bip_colisao_paddle(&self) { self.efeito("mixkit-space-shot-whoosh-3001.wav", 180); }
    pub fn bip_powerup(&self) { self.efeito("mixkit-space-coin-win-notification-271.wav", 510); }
    pub fn bip_vida_perdida(&self) { self.efeito("mixkit-arcade-space-shooter-dead-notification-272.wav", 940); }
    pub fn bip_fim_jogo(&self) { self.efeito("mixkit-arcade-fast-game-over-233.wav", 730); }
    pub fn bip_nivel_completo(&self) { self.efeito("mixkit-space-coin-win-notification-271.wav", 510); }
}

impl Default for ImpactAudio {
    fn default() -> Self { Self::novo() }
}
