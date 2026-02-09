-- Kamino Finance Substreams SQL Schema
-- For use with substreams-sink-sql (PostgreSQL)

-- ============================================================================
-- Lending Events
-- ============================================================================
CREATE TABLE IF NOT EXISTS kamino_lend_events (
    id VARCHAR PRIMARY KEY,
    tx_signature VARCHAR NOT NULL,
    slot BIGINT NOT NULL,
    block_timestamp TIMESTAMP NOT NULL,
    instruction_index INTEGER NOT NULL,
    event_type VARCHAR NOT NULL,
    "user" VARCHAR NOT NULL,
    obligation VARCHAR,
    lending_market VARCHAR,
    reserve VARCHAR,
    liquidity_mint VARCHAR,
    collateral_mint VARCHAR,
    amount NUMERIC(20,0) NOT NULL DEFAULT 0,
    min_acceptable_received_amount NUMERIC(20,0) DEFAULT 0,
    max_allowed_ltv_override_percent NUMERIC(20,0) DEFAULT 0,
    program_id VARCHAR NOT NULL,
    is_inner_instruction BOOLEAN DEFAULT FALSE
);

CREATE INDEX IF NOT EXISTS idx_lend_user ON kamino_lend_events("user");
CREATE INDEX IF NOT EXISTS idx_lend_type ON kamino_lend_events(event_type);
CREATE INDEX IF NOT EXISTS idx_lend_slot ON kamino_lend_events(slot);
CREATE INDEX IF NOT EXISTS idx_lend_reserve ON kamino_lend_events(reserve);
CREATE INDEX IF NOT EXISTS idx_lend_market ON kamino_lend_events(lending_market);

-- ============================================================================
-- Liquidity Events
-- ============================================================================
CREATE TABLE IF NOT EXISTS kamino_liquidity_events (
    id VARCHAR PRIMARY KEY,
    tx_signature VARCHAR NOT NULL,
    slot BIGINT NOT NULL,
    block_timestamp TIMESTAMP NOT NULL,
    instruction_index INTEGER NOT NULL,
    event_type VARCHAR NOT NULL,
    "user" VARCHAR NOT NULL,
    strategy VARCHAR,
    token_a_mint VARCHAR,
    token_b_mint VARCHAR,
    pool VARCHAR,
    amount_a NUMERIC(20,0) DEFAULT 0,
    amount_b NUMERIC(20,0) DEFAULT 0,
    shares NUMERIC(20,0) DEFAULT 0,
    program_id VARCHAR NOT NULL,
    is_inner_instruction BOOLEAN DEFAULT FALSE
);

CREATE INDEX IF NOT EXISTS idx_liq_user ON kamino_liquidity_events("user");
CREATE INDEX IF NOT EXISTS idx_liq_type ON kamino_liquidity_events(event_type);
CREATE INDEX IF NOT EXISTS idx_liq_slot ON kamino_liquidity_events(slot);

-- ============================================================================
-- Vault Events
-- ============================================================================
CREATE TABLE IF NOT EXISTS kamino_vault_events (
    id VARCHAR PRIMARY KEY,
    tx_signature VARCHAR NOT NULL,
    slot BIGINT NOT NULL,
    block_timestamp TIMESTAMP NOT NULL,
    instruction_index INTEGER NOT NULL,
    event_type VARCHAR NOT NULL,
    "user" VARCHAR NOT NULL,
    vault VARCHAR,
    reserve VARCHAR,
    token_mint VARCHAR,
    amount NUMERIC(20,0) DEFAULT 0,
    shares NUMERIC(20,0) DEFAULT 0,
    program_id VARCHAR NOT NULL,
    is_inner_instruction BOOLEAN DEFAULT FALSE
);

CREATE INDEX IF NOT EXISTS idx_vault_user ON kamino_vault_events("user");
CREATE INDEX IF NOT EXISTS idx_vault_type ON kamino_vault_events(event_type);
CREATE INDEX IF NOT EXISTS idx_vault_slot ON kamino_vault_events(slot);

-- ============================================================================
-- Multiply Events
-- ============================================================================
CREATE TABLE IF NOT EXISTS kamino_multiply_events (
    id VARCHAR PRIMARY KEY,
    tx_signature VARCHAR NOT NULL,
    slot BIGINT NOT NULL,
    block_timestamp TIMESTAMP NOT NULL,
    instruction_index INTEGER NOT NULL,
    event_type VARCHAR NOT NULL,
    "user" VARCHAR NOT NULL,
    obligation VARCHAR,
    collateral_reserve VARCHAR,
    debt_reserve VARCHAR,
    collateral_amount NUMERIC(20,0) DEFAULT 0,
    debt_amount NUMERIC(20,0) DEFAULT 0,
    program_id VARCHAR NOT NULL,
    is_inner_instruction BOOLEAN DEFAULT FALSE
);

CREATE INDEX IF NOT EXISTS idx_mult_user ON kamino_multiply_events("user");
CREATE INDEX IF NOT EXISTS idx_mult_type ON kamino_multiply_events(event_type);
CREATE INDEX IF NOT EXISTS idx_mult_slot ON kamino_multiply_events(slot);
