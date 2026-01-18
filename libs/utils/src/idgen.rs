use sonyflake::Sonyflake;

pub trait IdGenerator {
    fn generate_id(&self) -> u64;
}

pub struct SnowFlakeIdGenerator {
    sonyflake_id_gen: Sonyflake,
}

impl SnowFlakeIdGenerator {
    pub fn new() -> Self {
        let sonyflake_id_gen = Sonyflake::new().unwrap();
        Self { sonyflake_id_gen }
    }
}

impl IdGenerator for SnowFlakeIdGenerator {
    fn generate_id(&self) -> u64 {
        self.sonyflake_id_gen.next_id().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_id() {
        let id_generator = SnowFlakeIdGenerator::new();

        let id1 = id_generator.generate_id();
        let id2 = id_generator.generate_id();

        println!("Generated IDs: {}, {}", id1, id2);

        assert_ne!(id1, id2);
    }
}