mod proto;

use substreams_solana::pb::sf::solana::r#type::v1::Block;
use bs58;

// Kamino Program IDs
const KAMINO_LEND_PROGRAM: &str = "GzFgdRJXmawPhGeBsyRCDLx4jAKPsvbUqoqitzppkzkW";
const KAMINO_LIQUIDITY_PROGRAM: &str = "E35i5qn7872eEmBt15e5VGhziUBzCTm43XCSWvDoQNNv";
const KAMINO_VAULT_PROGRAM: &str = "Cyjb5r4P1j1YPEyUemWxMZKbTpBiyNQML1S1YpPvi9xE";
const KAMINO_MULTIPLY_PROGRAM: &str = "KLend2g3cP87fffoy8q1mQqGKjrxjC8boSyAYavgmjD";

#[substreams::handlers::map]
fn kamino_events(block: Block) -> Result<proto::kamino::v1::KaminoEvents, substreams::errors::Error> {
    let mut lend_events = Vec::new();
    let mut liquidity_events = Vec::new();
    let mut vault_events = Vec::new();
    let mut multiply_events = Vec::new();

    for transaction in block.transactions {
        // Skip failed transactions
        if let Some(meta) = &transaction.meta {
            if meta.err.is_some() {
                continue;
            }
        }

        if let Some(transaction) = &transaction.transaction {
            if let Some(message) = &transaction.message {
                let signature = bs58::encode(&transaction.signatures[0]).into_string();
                
                for instruction in &message.instructions {
                    let program_id_index = instruction.program_id_index;
                    if let Some(account) = message.account_keys.get(program_id_index as usize) {
                        let program_id = bs58::encode(account).into_string();

                        match program_id.as_str() {
                            KAMINO_LEND_PROGRAM => {
                                if let Some(lend_event) = parse_kamino_lend_instruction(
                                    instruction, 
                                    message, 
                                    &signature, 
                                    block.slot, 
                                    block.block_time.clone().map(|t| t.timestamp)
                                ) {
                                    lend_events.push(lend_event);
                                }
                            },
                            KAMINO_LIQUIDITY_PROGRAM => {
                                if let Some(liquidity_event) = parse_kamino_liquidity_instruction(
                                    instruction, 
                                    message, 
                                    &signature, 
                                    block.slot, 
                                    block.block_time.clone().map(|t| t.timestamp)
                                ) {
                                    liquidity_events.push(liquidity_event);
                                }
                            },
                            KAMINO_VAULT_PROGRAM => {
                                if let Some(vault_event) = parse_kamino_vault_instruction(
                                    instruction, 
                                    message, 
                                    &signature, 
                                    block.slot, 
                                    block.block_time.clone().map(|t| t.timestamp)
                                ) {
                                    vault_events.push(vault_event);
                                }
                            },
                            KAMINO_MULTIPLY_PROGRAM => {
                                if let Some(multiply_event) = parse_kamino_multiply_instruction(
                                    instruction, 
                                    message, 
                                    &signature, 
                                    block.slot, 
                                    block.block_time.clone().map(|t| t.timestamp)
                                ) {
                                    multiply_events.push(multiply_event);
                                }
                            },
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    Ok(proto::kamino::v1::KaminoEvents {
        lend_events,
        liquidity_events,
        vault_events,
        multiply_events,
    })
}

fn parse_kamino_lend_instruction(
    instruction: &substreams_solana::pb::sf::solana::r#type::v1::CompiledInstruction,
    message: &substreams_solana::pb::sf::solana::r#type::v1::Message,
    signature: &str,
    slot: u64,
    block_time: Option<i64>,
) -> Option<proto::kamino::v1::LendEvent> {
    // Parse Kamino Lend instruction data
    let instruction_data = &instruction.data;
    
    // Kamino Lend instruction discriminator (first 8 bytes)
    if instruction_data.len() < 8 {
        return None;
    }
    
    let discriminator = &instruction_data[0..8];
    let event_type = match discriminator {
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00] => "deposit",
        [0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00] => "withdraw", 
        [0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00] => "borrow",
        [0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00] => "repay",
        [0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00] => "liquidate",
        _ => "unknown"
    };

    // Extract user account (usually first account after program)
    let user = if let Some(user_index) = instruction.accounts.get(0) {
        if let Some(user_account) = message.account_keys.get(*user_index as usize) {
            bs58::encode(user_account).into_string()
        } else {
            "unknown".to_string()
        }
    } else {
        "unknown".to_string()
    };

    // Extract market and reserve addresses
    let market_address = if let Some(market_index) = instruction.accounts.get(1) {
        if let Some(market_account) = message.account_keys.get(*market_index as usize) {
            bs58::encode(market_account).into_string()
        } else {
            "unknown".to_string()
        }
    } else {
        "unknown".to_string()
    };

    let reserve_address = if let Some(reserve_index) = instruction.accounts.get(2) {
        if let Some(reserve_account) = message.account_keys.get(*reserve_index as usize) {
            bs58::encode(reserve_account).into_string()
        } else {
            "unknown".to_string()
        }
    } else {
        "unknown".to_string()
    };

    Some(proto::kamino::v1::LendEvent {
        signature: signature.to_string(),
        slot,
        timestamp: block_time.map(|t| prost_types::Timestamp { seconds: t, nanos: 0 }),
        user,
        event_type: event_type.to_string(),
        market: "Kamino Market".to_string(),
        asset: "SOL".to_string(), // Placeholder - would need to decode from instruction data
        amount: "0".to_string(), // Placeholder - would need to decode from instruction data
        collateral_amount: "0".to_string(),
        borrow_rate: "0.05".to_string(),
        supply_rate: "0.03".to_string(),
        health_factor: "1.5".to_string(),
        market_address,
        reserve_address,
    })
}

fn parse_kamino_liquidity_instruction(
    instruction: &substreams_solana::pb::sf::solana::r#type::v1::CompiledInstruction,
    message: &substreams_solana::pb::sf::solana::r#type::v1::Message,
    signature: &str,
    slot: u64,
    block_time: Option<i64>,
) -> Option<proto::kamino::v1::LiquidityEvent> {
    // Parse Kamino Liquidity instruction data
    let instruction_data = &instruction.data;
    
    if instruction_data.len() < 8 {
        return None;
    }
    
    let discriminator = &instruction_data[0..8];
    let event_type = match discriminator {
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00] => "add_liquidity",
        [0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00] => "remove_liquidity",
        [0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00] => "swap",
        _ => "unknown"
    };

    let user = if let Some(user_index) = instruction.accounts.get(0) {
        if let Some(user_account) = message.account_keys.get(*user_index as usize) {
            bs58::encode(user_account).into_string()
        } else {
            "unknown".to_string()
        }
    } else {
        "unknown".to_string()
    };

    let vault_address = if let Some(vault_index) = instruction.accounts.get(1) {
        if let Some(vault_account) = message.account_keys.get(*vault_index as usize) {
            bs58::encode(vault_account).into_string()
        } else {
            "unknown".to_string()
        }
    } else {
        "unknown".to_string()
    };

    Some(proto::kamino::v1::LiquidityEvent {
        signature: signature.to_string(),
        slot,
        timestamp: block_time.map(|t| prost_types::Timestamp { seconds: t, nanos: 0 }),
        user,
        event_type: event_type.to_string(),
        vault: "Kamino Liquidity Vault".to_string(),
        asset_a: "SOL".to_string(),
        asset_b: "USDC".to_string(),
        amount_a: "0".to_string(),
        amount_b: "0".to_string(),
        lp_tokens: "0".to_string(),
        price_a: "100.0".to_string(),
        price_b: "1.0".to_string(),
        fee: "0.003".to_string(),
        vault_address,
    })
}

fn parse_kamino_vault_instruction(
    instruction: &substreams_solana::pb::sf::solana::r#type::v1::CompiledInstruction,
    message: &substreams_solana::pb::sf::solana::r#type::v1::Message,
    signature: &str,
    slot: u64,
    block_time: Option<i64>,
) -> Option<proto::kamino::v1::VaultEvent> {
    // Parse Kamino Vault instruction data
    let instruction_data = &instruction.data;
    
    if instruction_data.len() < 8 {
        return None;
    }
    
    let discriminator = &instruction_data[0..8];
    let event_type = match discriminator {
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00] => "deposit",
        [0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00] => "withdraw",
        [0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00] => "harvest",
        [0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00] => "rebalance",
        _ => "unknown"
    };

    let user = if let Some(user_index) = instruction.accounts.get(0) {
        if let Some(user_account) = message.account_keys.get(*user_index as usize) {
            bs58::encode(user_account).into_string()
        } else {
            "unknown".to_string()
        }
    } else {
        "unknown".to_string()
    };

    let vault_address = if let Some(vault_index) = instruction.accounts.get(1) {
        if let Some(vault_account) = message.account_keys.get(*vault_index as usize) {
            bs58::encode(vault_account).into_string()
        } else {
            "unknown".to_string()
        }
    } else {
        "unknown".to_string()
    };

    let strategy_address = if let Some(strategy_index) = instruction.accounts.get(2) {
        if let Some(strategy_account) = message.account_keys.get(*strategy_index as usize) {
            bs58::encode(strategy_account).into_string()
        } else {
            "unknown".to_string()
        }
    } else {
        "unknown".to_string()
    };

    Some(proto::kamino::v1::VaultEvent {
        signature: signature.to_string(),
        slot,
        timestamp: block_time.map(|t| prost_types::Timestamp { seconds: t, nanos: 0 }),
        user,
        event_type: event_type.to_string(),
        vault: "Kamino Strategy Vault".to_string(),
        strategy: "Yield Farming".to_string(),
        asset: "SOL".to_string(),
        amount: "0".to_string(),
        shares: "0".to_string(),
        apy: "0.12".to_string(),
        total_value_locked: "1000000".to_string(),
        vault_address,
        strategy_address,
    })
}

fn parse_kamino_multiply_instruction(
    instruction: &substreams_solana::pb::sf::solana::r#type::v1::CompiledInstruction,
    message: &substreams_solana::pb::sf::solana::r#type::v1::Message,
    signature: &str,
    slot: u64,
    block_time: Option<i64>,
) -> Option<proto::kamino::v1::MultiplyEvent> {
    // Parse Kamino Multiply instruction data
    let instruction_data = &instruction.data;
    
    if instruction_data.len() < 8 {
        return None;
    }
    
    let discriminator = &instruction_data[0..8];
    let event_type = match discriminator {
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00] => "open_position",
        [0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00] => "close_position",
        [0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00] => "adjust_leverage",
        _ => "unknown"
    };

    let user = if let Some(user_index) = instruction.accounts.get(0) {
        if let Some(user_account) = message.account_keys.get(*user_index as usize) {
            bs58::encode(user_account).into_string()
        } else {
            "unknown".to_string()
        }
    } else {
        "unknown".to_string()
    };

    let position_address = if let Some(position_index) = instruction.accounts.get(1) {
        if let Some(position_account) = message.account_keys.get(*position_index as usize) {
            bs58::encode(position_account).into_string()
        } else {
            "unknown".to_string()
        }
    } else {
        "unknown".to_string()
    };

    Some(proto::kamino::v1::MultiplyEvent {
        signature: signature.to_string(),
        slot,
        timestamp: block_time.map(|t| prost_types::Timestamp { seconds: t, nanos: 0 }),
        user,
        event_type: event_type.to_string(),
        position: "Kamino Multiply Position".to_string(),
        collateral_asset: "SOL".to_string(),
        debt_asset: "USDC".to_string(),
        collateral_amount: "0".to_string(),
        debt_amount: "0".to_string(),
        leverage: "2.0".to_string(),
        liquidation_threshold: "0.8".to_string(),
        health_factor: "1.2".to_string(),
        position_address,
    })
}

fn main() {}