use core::fmt;
use rand_chacha::{
    ChaCha20Rng,
    rand_core::{Rng, SeedableRng, TryCryptoRng, TryRng},
};
use sha2::{Digest, Sha256};

pub const MAX_REQUEST_BYTES: usize = 1 << 20; // 2^20 -> 1Mb

#[derive(Debug)]
pub enum GeneratorError {
    NotSeeded,
    TooMuchData,
}

impl fmt::Display for GeneratorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GeneratorError::NotSeeded => {
                write!(f, "Generator is not seeded!")
            }
            GeneratorError::TooMuchData => {
                write!(f, "Too much data requested! Max 1Mb!")
            }
        }
    }
}

impl std::error::Error for GeneratorError {}

#[derive(Debug)]
pub struct Generator {
    rng: ChaCha20Rng,
    pub seeded: bool,
}

impl Generator {
    pub fn new() -> Self {
        let init_seed = Default::default();
        let rng = ChaCha20Rng::from_seed(init_seed);

        Generator { rng, seeded: false }
    }

    pub fn reseed(&mut self, input: &[u8]) {
        let mut hasher = Sha256::new();
        let old_seed = self.rng.get_seed();

        hasher.update(old_seed);
        hasher.update(input);

        let seed: [u8; 32] = hasher.finalize().into();

        let pos = self.rng.get_word_pos();
        self.rng = ChaCha20Rng::from_seed(seed);
        self.rng.set_word_pos(pos + 16);

        self.seeded = true;
    }
}

impl TryRng for Generator {
    type Error = GeneratorError;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        let mut buffer = [0u8; 4];
        self.try_fill_bytes(&mut buffer)?;

        Ok(u32::from_le_bytes(buffer))
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        let mut buffer = [0u8; 8];
        self.try_fill_bytes(&mut buffer)?;

        Ok(u64::from_le_bytes(buffer))
    }

    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Self::Error> {
        if !self.seeded {
            return Err(GeneratorError::NotSeeded);
        }

        if dst.len() > MAX_REQUEST_BYTES {
            return Err(GeneratorError::TooMuchData);
        }

        match self.rng.try_fill_bytes(dst) {
            Ok(()) => (),
        }

        // Rekey with the next 256 bits of the CSPRNG
        let mut new_key = [0u8; 32];
        self.rng.fill_bytes(&mut new_key);

        let pos = self.rng.get_word_pos();
        self.rng = ChaCha20Rng::from_seed(new_key);
        self.rng.set_word_pos(pos);

        Ok(())
    }
}

impl SeedableRng for Generator {
    type Seed = [u8; 32];

    fn from_seed(seed: Self::Seed) -> Self {
        let rng = ChaCha20Rng::from_seed(seed);
        Generator { rng, seeded: true }
    }
}

impl TryCryptoRng for Generator {}
