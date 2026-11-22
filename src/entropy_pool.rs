use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy)]
pub struct EntropyPool {
    state: [u8; 32],
    count: usize,
}

impl EntropyPool {
    pub fn new() -> Self {
        EntropyPool {
            state: [0; 32],
            count: 0,
        }
    }

    pub fn mix(&mut self, input: &[u8]) {
        // Not sure yet if I should use &str or &[u8].
        let mut hasher = Sha256::new();

        hasher.update(self.state);
        hasher.update(input);

        self.state = hasher.finalize().into();
        self.count += 1;
    }

    pub fn size(&self) -> usize {
        self.count
    }

    pub fn take_state(&mut self) -> [u8; 32] {
        let current_state = self.state;

        self.state = [0; 32];
        self.count = 0;

        current_state
    }
}

#[cfg(test)]
mod tests {
    use super::EntropyPool;

    #[test]
    fn mix_data() {
        let mut pool = EntropyPool::new();

        pool.mix("Hello world!".as_bytes());
        assert_eq!(
            pool.state,
            [
                0x18, 0xfc, 0x39, 0xe2, 0xf9, 0xd0, 0xd9, 0x1b, 0x06, 0xe1, 0x1e, 0x4e, 0x2f, 0x6d,
                0x5d, 0x34, 0x86, 0x58, 0x72, 0x5a, 0x09, 0xbb, 0xb8, 0x42, 0xec, 0x19, 0x59, 0x37,
                0xa7, 0x31, 0x48, 0xda
            ]
        );
        assert_eq!(pool.count, 1);

        pool.mix("123".as_bytes());
        assert_eq!(
            pool.state,
            [
                0xf1, 0xb5, 0xb2, 0x64, 0x3b, 0xcf, 0x32, 0xf2, 0x44, 0xa6, 0x14, 0x35, 0x7e, 0x1d,
                0x42, 0x9d, 0xfd, 0x6b, 0xb7, 0xf7, 0x82, 0x31, 0x6c, 0x08, 0x52, 0x43, 0xb9, 0x6d,
                0xb8, 0x0b, 0x91, 0x48
            ]
        );
        assert_eq!(pool.count, 2);
    }

    #[test]
    fn take_state_and_reset() {
        let mut pool = EntropyPool::new();

        pool.mix("Hello world!".as_bytes());

        let state = pool.take_state();

        assert_eq!(
            state,
            [
                0x18, 0xfc, 0x39, 0xe2, 0xf9, 0xd0, 0xd9, 0x1b, 0x06, 0xe1, 0x1e, 0x4e, 0x2f, 0x6d,
                0x5d, 0x34, 0x86, 0x58, 0x72, 0x5a, 0x09, 0xbb, 0xb8, 0x42, 0xec, 0x19, 0x59, 0x37,
                0xa7, 0x31, 0x48, 0xda
            ]
        );

        assert_eq!(pool.state, [0; 32]);
    }
}
