use crate::types::ContractConfig;
use std::collections::HashMap;

pub fn get_contract_config(chain_id: u64, neg_risk: bool) -> Option<ContractConfig> {
    let confs = [
        (
            137,
            ContractConfig {
                exchange: "0x4bFb41d5B3570DeFd03C39a9A4D8dE6Bd8B8982E".to_string(),
                collateral: "0x2791Bca1f2de4661ED88A30C99A7a9449Aa84174".to_string(),
                conditional_tokens: "0x4D97DCd97eC945f40cF65F87097ACe5EA0476045".to_string(),
            },
        ),
        (
            80002,
            ContractConfig {
                exchange: "0xdFE02Eb6733538f8Ea35D585af8DE5958AD99E40".to_string(),
                collateral: "0x9c4e1703476e875070ee25b56a58b008cfb8fa78".to_string(),
                conditional_tokens: "0x69308FB512518e39F9b16112fA8d994F4e2Bf8bB".to_string(),
            },
        ),
    ];
    let configs: HashMap<u64, ContractConfig> =confs.into_iter().collect();
    
    let net_risk_confs = [
        (
            137,
            ContractConfig {
                exchange: "0xC5d563A36AE78145C45a50134d48A1215220f80a".to_string(),
                collateral: "0x2791bca1f2de4661ed88a30c99a7a9449aa84174".to_string(),
                conditional_tokens: "0x4D97DCd97eC945f40cF65F87097ACe5EA0476045".to_string(),
            },
        ),
        (
            80002,
            ContractConfig {
                exchange: "0xd91E80cF2E7be2e162c6513ceD06f1dD0dA35296".to_string(),
                collateral: "0x9c4e1703476e875070ee25b56a58b008cfb8fa78".to_string(),
                conditional_tokens: "0x69308FB512518e39F9b16112fA8d994F4e2Bf8bB".to_string(),
            },
        ),
    ];

    let neg_risk_configs: HashMap<u64, ContractConfig> = net_risk_confs.into_iter().collect();

    if neg_risk {
        neg_risk_configs.get(&chain_id).cloned()
    } else {
        configs.get(&chain_id).cloned()
    }
}
