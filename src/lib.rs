mod pb;

use pb::kamino::v1 as kamino;
use sha2::{Digest, Sha256};
use substreams::errors::Error;
use substreams::prelude::*;
use substreams_database_change::pb::sf::substreams::sink::database::v1::DatabaseChanges;
use substreams_database_change::tables::Tables;
use substreams_solana::pb::sf::solana::r#type::v1::Block;

// ============================================================================
// Kamino Program IDs
// ============================================================================
const KLEND_PROGRAM: &str = "KLend2g3cP87fffoy8q1mQqGKjrxjC8boSyAYavgmjD";
const LIQUIDITY_PROGRAM: &str = "E35i5qn7872eEmBt15e5VGhziUBzCTm43XCSWvDoQNNv";
const KVAULT_PROGRAM: &str = "kvauTFR3qESFtbxNsJnCU5yCCGPKGastMCHSsXzkvba";
const KFARMS_PROGRAM: &str = "FarmsPZpWu9i7Kky8tPN37rs2TpmMrAZrC7S7vJa91Hr";

// ============================================================================
// Anchor Discriminator Helper
// ============================================================================

fn anchor_discriminator(instruction_name: &str) -> [u8; 8] {
    let preimage = format!("global:{}", instruction_name);
    let hash = Sha256::digest(preimage.as_bytes());
    let mut disc = [0u8; 8];
    disc.copy_from_slice(&hash[..8]);
    disc
}

fn parse_u64_le(data: &[u8], offset: usize) -> u64 {
    if data.len() < offset + 8 {
        return 0;
    }
    u64::from_le_bytes(data[offset..offset + 8].try_into().unwrap_or([0u8; 8]))
}

fn resolve_account(
    account_keys: &[Vec<u8>],
    index: usize,
) -> String {
    account_keys
        .get(index)
        .map(|k| bs58::encode(k).into_string())
        .unwrap_or_default()
}

// ============================================================================
// MAP: Extract all Kamino events
// ============================================================================

#[substreams::handlers::map]
fn map_kamino_events(block: Block) -> Result<kamino::KaminoEvents, Error> {
    let slot = block.slot;
    let timestamp = block.block_time.as_ref().map(|t| prost_types::Timestamp {
        seconds: t.timestamp,
        nanos: 0,
    });
    let block_hash = bs58::encode(&block.blockhash).into_string();

    let mut lend_events = Vec::new();
    let mut liquidity_events = Vec::new();
    let mut vault_events = Vec::new();
    let mut multiply_events = Vec::new();

    for tx in &block.transactions {
        // Skip failed transactions
        if let Some(meta) = &tx.meta {
            if meta.err.is_some() {
                continue;
            }
        } else {
            continue;
        }

        let transaction = match &tx.transaction {
            Some(t) => t,
            None => continue,
        };

        let message = match &transaction.message {
            Some(m) => m,
            None => continue,
        };

        let signature = if !transaction.signatures.is_empty() {
            bs58::encode(&transaction.signatures[0]).into_string()
        } else {
            continue;
        };

        // Build full account keys list (static + loaded)
        let mut all_account_keys: Vec<Vec<u8>> = message.account_keys.clone();
        if let Some(meta) = &tx.meta {
            all_account_keys.extend(meta.loaded_writable_addresses.clone());
            all_account_keys.extend(meta.loaded_readonly_addresses.clone());
        }

        // Process top-level instructions
        for (idx, instruction) in message.instructions.iter().enumerate() {
            let program_id = resolve_account(&all_account_keys, instruction.program_id_index as usize);

            process_instruction(
                &program_id,
                &instruction.data,
                &instruction.accounts,
                &all_account_keys,
                &signature,
                slot,
                &timestamp,
                idx as u32,
                false,
                &mut lend_events,
                &mut liquidity_events,
                &mut vault_events,
                &mut multiply_events,
            );
        }

        // Process inner instructions (CPI calls)
        if let Some(meta) = &tx.meta {
            for inner_instructions in &meta.inner_instructions {
                for inner in &inner_instructions.instructions {
                    let program_id = resolve_account(&all_account_keys, inner.program_id_index as usize);

                    process_instruction(
                        &program_id,
                        &inner.data,
                        &inner.accounts,
                        &all_account_keys,
                        &signature,
                        slot,
                        &timestamp,
                        inner_instructions.index,
                        true,
                        &mut lend_events,
                        &mut liquidity_events,
                        &mut vault_events,
                        &mut multiply_events,
                    );
                }
            }
        }
    }

    Ok(kamino::KaminoEvents {
        block_info: Some(kamino::BlockInfo {
            slot,
            timestamp: timestamp.clone(),
            block_hash,
            lend_event_count: lend_events.len() as u32,
            liquidity_event_count: liquidity_events.len() as u32,
            vault_event_count: vault_events.len() as u32,
            multiply_event_count: multiply_events.len() as u32,
        }),
        lend_events,
        liquidity_events,
        vault_events,
        multiply_events,
    })
}

#[allow(clippy::too_many_arguments)]
fn process_instruction(
    program_id: &str,
    data: &[u8],
    accounts: &[u8],
    all_account_keys: &[Vec<u8>],
    signature: &str,
    slot: u64,
    timestamp: &Option<prost_types::Timestamp>,
    instruction_index: u32,
    is_inner: bool,
    lend_events: &mut Vec<kamino::LendEvent>,
    liquidity_events: &mut Vec<kamino::LiquidityEvent>,
    vault_events: &mut Vec<kamino::VaultEvent>,
    multiply_events: &mut Vec<kamino::MultiplyEvent>,
) {
    if data.len() < 8 {
        return;
    }

    let disc = &data[0..8];

    match program_id {
        KLEND_PROGRAM => {
            if let Some(event) = parse_klend_instruction(
                disc, data, accounts, all_account_keys, signature, slot, timestamp,
                instruction_index, is_inner,
            ) {
                lend_events.push(event);
            }
        }
        LIQUIDITY_PROGRAM => {
            if let Some(event) = parse_liquidity_instruction(
                disc, data, accounts, all_account_keys, signature, slot, timestamp,
                instruction_index, is_inner,
            ) {
                liquidity_events.push(event);
            }
        }
        KVAULT_PROGRAM => {
            if let Some(event) = parse_vault_instruction(
                disc, data, accounts, all_account_keys, signature, slot, timestamp,
                instruction_index, is_inner,
            ) {
                vault_events.push(event);
            }
        }
        KFARMS_PROGRAM => {
            if let Some(event) = parse_multiply_instruction(
                disc, data, accounts, all_account_keys, signature, slot, timestamp,
                instruction_index, is_inner,
            ) {
                multiply_events.push(event);
            }
        }
        _ => {}
    }
}

// ============================================================================
// klend Instruction Parser
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn parse_klend_instruction(
    disc: &[u8],
    data: &[u8],
    accounts: &[u8],
    all_keys: &[Vec<u8>],
    signature: &str,
    slot: u64,
    timestamp: &Option<prost_types::Timestamp>,
    instruction_index: u32,
    is_inner: bool,
) -> Option<kamino::LendEvent> {
    // Match Anchor discriminators
    let (event_type, amount) = if disc == anchor_discriminator("deposit_reserve_liquidity") {
        ("deposit", parse_u64_le(data, 8))
    } else if disc == anchor_discriminator("redeem_reserve_collateral") {
        ("withdraw", parse_u64_le(data, 8))
    } else if disc == anchor_discriminator("borrow_obligation_liquidity")
        || disc == anchor_discriminator("borrow_obligation_liquidity_v2")
    {
        ("borrow", parse_u64_le(data, 8))
    } else if disc == anchor_discriminator("repay_obligation_liquidity")
        || disc == anchor_discriminator("repay_obligation_liquidity_v2")
    {
        ("repay", parse_u64_le(data, 8))
    } else if disc == anchor_discriminator("deposit_obligation_collateral")
        || disc == anchor_discriminator("deposit_obligation_collateral_v2")
    {
        ("deposit_collateral", parse_u64_le(data, 8))
    } else if disc == anchor_discriminator("withdraw_obligation_collateral")
        || disc == anchor_discriminator("withdraw_obligation_collateral_v2")
    {
        ("withdraw_collateral", parse_u64_le(data, 8))
    } else if disc == anchor_discriminator("deposit_reserve_liquidity_and_obligation_collateral")
        || disc == anchor_discriminator("deposit_reserve_liquidity_and_obligation_collateral_v2")
    {
        ("deposit_and_collateralize", parse_u64_le(data, 8))
    } else if disc
        == anchor_discriminator("withdraw_obligation_collateral_and_redeem_reserve_collateral")
        || disc
            == anchor_discriminator(
                "withdraw_obligation_collateral_and_redeem_reserve_collateral_v2",
            )
    {
        ("withdraw_and_redeem", parse_u64_le(data, 8))
    } else if disc == anchor_discriminator("liquidate_obligation_and_redeem_reserve_collateral")
        || disc
            == anchor_discriminator("liquidate_obligation_and_redeem_reserve_collateral_v2")
    {
        ("liquidate", parse_u64_le(data, 8))
    } else if disc == anchor_discriminator("flash_borrow_reserve_liquidity") {
        ("flash_borrow", parse_u64_le(data, 8))
    } else if disc == anchor_discriminator("flash_repay_reserve_liquidity") {
        ("flash_repay", parse_u64_le(data, 8))
    } else if disc == anchor_discriminator("refresh_reserve") {
        ("refresh_reserve", 0)
    } else if disc == anchor_discriminator("refresh_obligation") {
        ("refresh_obligation", 0)
    } else if disc == anchor_discriminator("init_obligation") {
        ("init_obligation", 0)
    } else if disc == anchor_discriminator("repay_and_withdraw_and_redeem") {
        ("repay_and_withdraw", parse_u64_le(data, 8))
    } else if disc == anchor_discriminator("deposit_and_withdraw") {
        ("deposit_and_withdraw", parse_u64_le(data, 8))
    } else {
        return None;
    };

    // Liquidation extra params
    let (min_acceptable, max_ltv_override) = if event_type == "liquidate" && data.len() >= 24 {
        (parse_u64_le(data, 16), parse_u64_le(data, 24))
    } else {
        (0, 0)
    };

    // Extract account addresses from the accounts index array
    let user = account_at(accounts, all_keys, 0);
    let obligation = account_at(accounts, all_keys, 1);
    let lending_market = account_at(accounts, all_keys, 2);
    let reserve = account_at(accounts, all_keys, 3);
    let liquidity_mint = account_at(accounts, all_keys, 4);
    let collateral_mint = account_at(accounts, all_keys, 5);

    Some(kamino::LendEvent {
        tx_signature: signature.to_string(),
        slot,
        timestamp: timestamp.clone(),
        instruction_index,
        event_type: event_type.to_string(),
        user,
        obligation,
        lending_market,
        reserve,
        liquidity_mint,
        collateral_mint,
        amount,
        min_acceptable_received_amount: min_acceptable,
        max_allowed_ltv_override_percent: max_ltv_override,
        program_id: KLEND_PROGRAM.to_string(),
        is_inner_instruction: is_inner,
    })
}

// ============================================================================
// Liquidity Instruction Parser
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn parse_liquidity_instruction(
    disc: &[u8],
    data: &[u8],
    accounts: &[u8],
    all_keys: &[Vec<u8>],
    signature: &str,
    slot: u64,
    timestamp: &Option<prost_types::Timestamp>,
    instruction_index: u32,
    is_inner: bool,
) -> Option<kamino::LiquidityEvent> {
    let (event_type, amount_a, amount_b) =
        if disc == anchor_discriminator("deposit") {
            ("deposit", parse_u64_le(data, 8), parse_u64_le(data, 16))
        } else if disc == anchor_discriminator("withdraw") {
            ("withdraw", parse_u64_le(data, 8), 0)
        } else if disc == anchor_discriminator("invest") {
            ("invest", parse_u64_le(data, 8), parse_u64_le(data, 16))
        } else if disc == anchor_discriminator("divest") {
            ("divest", parse_u64_le(data, 8), 0)
        } else if disc == anchor_discriminator("rebalance") {
            ("rebalance", 0, 0)
        } else if disc == anchor_discriminator("swap") {
            ("swap", parse_u64_le(data, 8), parse_u64_le(data, 16))
        } else {
            return None;
        };

    let user = account_at(accounts, all_keys, 0);
    let strategy = account_at(accounts, all_keys, 1);
    let token_a_mint = account_at(accounts, all_keys, 2);
    let token_b_mint = account_at(accounts, all_keys, 3);
    let pool = account_at(accounts, all_keys, 4);

    Some(kamino::LiquidityEvent {
        tx_signature: signature.to_string(),
        slot,
        timestamp: timestamp.clone(),
        instruction_index,
        event_type: event_type.to_string(),
        user,
        strategy,
        token_a_mint,
        token_b_mint,
        pool,
        amount_a,
        amount_b,
        shares: 0,
        program_id: LIQUIDITY_PROGRAM.to_string(),
        is_inner_instruction: is_inner,
    })
}

// ============================================================================
// Vault Instruction Parser
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn parse_vault_instruction(
    disc: &[u8],
    data: &[u8],
    accounts: &[u8],
    all_keys: &[Vec<u8>],
    signature: &str,
    slot: u64,
    timestamp: &Option<prost_types::Timestamp>,
    instruction_index: u32,
    is_inner: bool,
) -> Option<kamino::VaultEvent> {
    let (event_type, amount) = if disc == anchor_discriminator("deposit") {
        ("deposit", parse_u64_le(data, 8))
    } else if disc == anchor_discriminator("withdraw") {
        ("withdraw", parse_u64_le(data, 8))
    } else if disc == anchor_discriminator("invest") {
        ("invest", parse_u64_le(data, 8))
    } else if disc == anchor_discriminator("divest") {
        ("divest", parse_u64_le(data, 8))
    } else {
        return None;
    };

    let user = account_at(accounts, all_keys, 0);
    let vault = account_at(accounts, all_keys, 1);
    let reserve = account_at(accounts, all_keys, 2);
    let token_mint = account_at(accounts, all_keys, 3);

    Some(kamino::VaultEvent {
        tx_signature: signature.to_string(),
        slot,
        timestamp: timestamp.clone(),
        instruction_index,
        event_type: event_type.to_string(),
        user,
        vault,
        reserve,
        token_mint,
        amount,
        shares: 0,
        program_id: KVAULT_PROGRAM.to_string(),
        is_inner_instruction: is_inner,
    })
}

// ============================================================================
// Multiply / Farms Instruction Parser
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn parse_multiply_instruction(
    disc: &[u8],
    _data: &[u8],
    accounts: &[u8],
    all_keys: &[Vec<u8>],
    signature: &str,
    slot: u64,
    timestamp: &Option<prost_types::Timestamp>,
    instruction_index: u32,
    is_inner: bool,
) -> Option<kamino::MultiplyEvent> {
    let (event_type, collateral_amount, debt_amount) =
        if disc == anchor_discriminator("init_user_farm") {
            ("init_farm", 0, 0)
        } else if disc == anchor_discriminator("refresh_obligation_farms_for_reserve") {
            ("refresh_farms", 0, 0)
        } else if disc == anchor_discriminator("init_obligation_farms_for_reserve") {
            ("init_obligation_farms", 0, 0)
        } else {
            return None;
        };

    let user = account_at(accounts, all_keys, 0);
    let obligation = account_at(accounts, all_keys, 1);
    let collateral_reserve = account_at(accounts, all_keys, 2);
    let debt_reserve = account_at(accounts, all_keys, 3);

    Some(kamino::MultiplyEvent {
        tx_signature: signature.to_string(),
        slot,
        timestamp: timestamp.clone(),
        instruction_index,
        event_type: event_type.to_string(),
        user,
        obligation,
        collateral_reserve,
        debt_reserve,
        collateral_amount,
        debt_amount,
        program_id: KFARMS_PROGRAM.to_string(),
        is_inner_instruction: is_inner,
    })
}

fn account_at(accounts: &[u8], all_keys: &[Vec<u8>], index: usize) -> String {
    accounts
        .get(index)
        .and_then(|&account_index| all_keys.get(account_index as usize))
        .map(|key| bs58::encode(key).into_string())
        .unwrap_or_default()
}

// ============================================================================
// STORE: Track reserve metadata
// ============================================================================

#[substreams::handlers::store]
fn store_reserves(events: kamino::KaminoEvents, store: StoreSetProto<kamino::ReserveInfo>) {
    for event in &events.lend_events {
        if event.reserve.is_empty() {
            continue;
        }

        let info = kamino::ReserveInfo {
            reserve_address: event.reserve.clone(),
            lending_market: event.lending_market.clone(),
            liquidity_mint: event.liquidity_mint.clone(),
            collateral_mint: event.collateral_mint.clone(),
            first_seen_slot: event.slot,
            last_updated_slot: event.slot,
            total_deposits: if event.event_type == "deposit"
                || event.event_type == "deposit_and_collateralize"
            {
                event.amount
            } else {
                0
            },
            total_borrows: if event.event_type == "borrow" {
                event.amount
            } else {
                0
            },
        };

        store.set(0, &event.reserve, &info);
    }
}

// ============================================================================
// STORE: Track user positions
// ============================================================================

#[substreams::handlers::store]
fn store_user_positions(
    events: kamino::KaminoEvents,
    store: StoreSetProto<kamino::UserPosition>,
) {
    for event in &events.lend_events {
        if event.user.is_empty() || event.reserve.is_empty() {
            continue;
        }

        let key = format!("{}:{}", event.user, event.reserve);

        let deposited = match event.event_type.as_str() {
            "deposit" | "deposit_and_collateralize" | "deposit_collateral" => event.amount,
            _ => 0,
        };

        let borrowed = match event.event_type.as_str() {
            "borrow" => event.amount,
            _ => 0,
        };

        let position = kamino::UserPosition {
            user: event.user.clone(),
            obligation: event.obligation.clone(),
            reserve: event.reserve.clone(),
            deposited,
            borrowed,
            last_updated_slot: event.slot,
        };

        store.set(0, &key, &position);
    }
}

// ============================================================================
// DB_OUT: SQL Sink Output
// ============================================================================

#[substreams::handlers::map]
fn db_out(events: kamino::KaminoEvents) -> Result<DatabaseChanges, Error> {
    let mut tables = Tables::new();

    for event in &events.lend_events {
        let id = format!("{}:{}", event.tx_signature, event.instruction_index);
        let ts = event
            .timestamp
            .as_ref()
            .map(|t| t.seconds.to_string())
            .unwrap_or_default();

        tables
            .create_row("kamino_lend_events", &id)
            .set("tx_signature", &event.tx_signature)
            .set("slot", event.slot as i64)
            .set("block_timestamp", &ts)
            .set("instruction_index", event.instruction_index as i32)
            .set("event_type", &event.event_type)
            .set("user", &event.user)
            .set("obligation", &event.obligation)
            .set("lending_market", &event.lending_market)
            .set("reserve", &event.reserve)
            .set("liquidity_mint", &event.liquidity_mint)
            .set("collateral_mint", &event.collateral_mint)
            .set("amount", event.amount.to_string())
            .set(
                "min_acceptable_received_amount",
                event.min_acceptable_received_amount.to_string(),
            )
            .set(
                "max_allowed_ltv_override_percent",
                event.max_allowed_ltv_override_percent.to_string(),
            )
            .set("program_id", &event.program_id)
            .set("is_inner_instruction", event.is_inner_instruction);
    }

    for event in &events.liquidity_events {
        let id = format!("{}:{}", event.tx_signature, event.instruction_index);
        let ts = event
            .timestamp
            .as_ref()
            .map(|t| t.seconds.to_string())
            .unwrap_or_default();

        tables
            .create_row("kamino_liquidity_events", &id)
            .set("tx_signature", &event.tx_signature)
            .set("slot", event.slot as i64)
            .set("block_timestamp", &ts)
            .set("instruction_index", event.instruction_index as i32)
            .set("event_type", &event.event_type)
            .set("user", &event.user)
            .set("strategy", &event.strategy)
            .set("token_a_mint", &event.token_a_mint)
            .set("token_b_mint", &event.token_b_mint)
            .set("pool", &event.pool)
            .set("amount_a", event.amount_a.to_string())
            .set("amount_b", event.amount_b.to_string())
            .set("shares", event.shares.to_string())
            .set("program_id", &event.program_id)
            .set("is_inner_instruction", event.is_inner_instruction);
    }

    for event in &events.vault_events {
        let id = format!("{}:{}", event.tx_signature, event.instruction_index);
        let ts = event
            .timestamp
            .as_ref()
            .map(|t| t.seconds.to_string())
            .unwrap_or_default();

        tables
            .create_row("kamino_vault_events", &id)
            .set("tx_signature", &event.tx_signature)
            .set("slot", event.slot as i64)
            .set("block_timestamp", &ts)
            .set("instruction_index", event.instruction_index as i32)
            .set("event_type", &event.event_type)
            .set("user", &event.user)
            .set("vault", &event.vault)
            .set("reserve", &event.reserve)
            .set("token_mint", &event.token_mint)
            .set("amount", event.amount.to_string())
            .set("shares", event.shares.to_string())
            .set("program_id", &event.program_id)
            .set("is_inner_instruction", event.is_inner_instruction);
    }

    for event in &events.multiply_events {
        let id = format!("{}:{}", event.tx_signature, event.instruction_index);
        let ts = event
            .timestamp
            .as_ref()
            .map(|t| t.seconds.to_string())
            .unwrap_or_default();

        tables
            .create_row("kamino_multiply_events", &id)
            .set("tx_signature", &event.tx_signature)
            .set("slot", event.slot as i64)
            .set("block_timestamp", &ts)
            .set("instruction_index", event.instruction_index as i32)
            .set("event_type", &event.event_type)
            .set("user", &event.user)
            .set("obligation", &event.obligation)
            .set("collateral_reserve", &event.collateral_reserve)
            .set("debt_reserve", &event.debt_reserve)
            .set("collateral_amount", event.collateral_amount.to_string())
            .set("debt_amount", event.debt_amount.to_string())
            .set("program_id", &event.program_id)
            .set("is_inner_instruction", event.is_inner_instruction);
    }

    Ok(tables.to_database_changes())
}
