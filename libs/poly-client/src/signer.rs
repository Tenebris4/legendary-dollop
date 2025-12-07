use alloy_primitives::{Address, B256, Signature};
use alloy_signer::Signer;
use alloy_signer::k256::ecdsa::SigningKey;
use alloy_signer_local::{LocalSigner, PrivateKeySigner};
use alloy_sol_types::SolStruct;

#[derive(Clone)]
pub struct PolySigner {
    wallet: PrivateKeySigner,
}

impl PolySigner {
    pub fn new(private_key: &str, chain_id: u64) -> Self {
        let wallet: PrivateKeySigner = private_key
            .parse::<LocalSigner<SigningKey>>()
            .unwrap()
            .with_chain_id(Some(chain_id));
        Self { wallet }
    }

    pub fn address(&self) -> Address {
        self.wallet.address()
    }

    pub fn get_chain_id(&self) -> u64 {
        self.wallet.chain_id().unwrap()
    }

    pub async fn sign_typed_data<T: SolStruct + Send + Sync>(
        &self,
        hash: &B256,
    ) -> alloy_signer::Result<Signature> {
        self.wallet.sign_hash(hash).await
    }
}
