/// Main events container
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct KaminoEvents {
    #[prost(message, repeated, tag = "1")]
    pub lend_events: ::prost::alloc::vec::Vec<LendEvent>,
    #[prost(message, repeated, tag = "2")]
    pub liquidity_events: ::prost::alloc::vec::Vec<LiquidityEvent>,
    #[prost(message, repeated, tag = "3")]
    pub vault_events: ::prost::alloc::vec::Vec<VaultEvent>,
    #[prost(message, repeated, tag = "4")]
    pub multiply_events: ::prost::alloc::vec::Vec<MultiplyEvent>,
}
/// Kamino Lend Program Events
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct LendEvent {
    #[prost(string, tag = "1")]
    pub signature: ::prost::alloc::string::String,
    #[prost(uint64, tag = "2")]
    pub slot: u64,
    #[prost(message, optional, tag = "3")]
    pub timestamp: ::core::option::Option<::prost_types::Timestamp>,
    #[prost(string, tag = "4")]
    pub user: ::prost::alloc::string::String,
    /// deposit, withdraw, borrow, repay, liquidate
    #[prost(string, tag = "5")]
    pub event_type: ::prost::alloc::string::String,
    #[prost(string, tag = "6")]
    pub market: ::prost::alloc::string::String,
    #[prost(string, tag = "7")]
    pub asset: ::prost::alloc::string::String,
    #[prost(string, tag = "8")]
    pub amount: ::prost::alloc::string::String,
    #[prost(string, tag = "9")]
    pub collateral_amount: ::prost::alloc::string::String,
    #[prost(string, tag = "10")]
    pub borrow_rate: ::prost::alloc::string::String,
    #[prost(string, tag = "11")]
    pub supply_rate: ::prost::alloc::string::String,
    #[prost(string, tag = "12")]
    pub health_factor: ::prost::alloc::string::String,
    #[prost(string, tag = "13")]
    pub market_address: ::prost::alloc::string::String,
    #[prost(string, tag = "14")]
    pub reserve_address: ::prost::alloc::string::String,
}
/// Kamino Liquidity Program Events
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct LiquidityEvent {
    #[prost(string, tag = "1")]
    pub signature: ::prost::alloc::string::String,
    #[prost(uint64, tag = "2")]
    pub slot: u64,
    #[prost(message, optional, tag = "3")]
    pub timestamp: ::core::option::Option<::prost_types::Timestamp>,
    #[prost(string, tag = "4")]
    pub user: ::prost::alloc::string::String,
    /// add_liquidity, remove_liquidity, swap
    #[prost(string, tag = "5")]
    pub event_type: ::prost::alloc::string::String,
    #[prost(string, tag = "6")]
    pub vault: ::prost::alloc::string::String,
    #[prost(string, tag = "7")]
    pub asset_a: ::prost::alloc::string::String,
    #[prost(string, tag = "8")]
    pub asset_b: ::prost::alloc::string::String,
    #[prost(string, tag = "9")]
    pub amount_a: ::prost::alloc::string::String,
    #[prost(string, tag = "10")]
    pub amount_b: ::prost::alloc::string::String,
    #[prost(string, tag = "11")]
    pub lp_tokens: ::prost::alloc::string::String,
    #[prost(string, tag = "12")]
    pub price_a: ::prost::alloc::string::String,
    #[prost(string, tag = "13")]
    pub price_b: ::prost::alloc::string::String,
    #[prost(string, tag = "14")]
    pub fee: ::prost::alloc::string::String,
    #[prost(string, tag = "15")]
    pub vault_address: ::prost::alloc::string::String,
}
/// Kamino Vault Program Events
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct VaultEvent {
    #[prost(string, tag = "1")]
    pub signature: ::prost::alloc::string::String,
    #[prost(uint64, tag = "2")]
    pub slot: u64,
    #[prost(message, optional, tag = "3")]
    pub timestamp: ::core::option::Option<::prost_types::Timestamp>,
    #[prost(string, tag = "4")]
    pub user: ::prost::alloc::string::String,
    /// deposit, withdraw, harvest, rebalance
    #[prost(string, tag = "5")]
    pub event_type: ::prost::alloc::string::String,
    #[prost(string, tag = "6")]
    pub vault: ::prost::alloc::string::String,
    #[prost(string, tag = "7")]
    pub strategy: ::prost::alloc::string::String,
    #[prost(string, tag = "8")]
    pub asset: ::prost::alloc::string::String,
    #[prost(string, tag = "9")]
    pub amount: ::prost::alloc::string::String,
    #[prost(string, tag = "10")]
    pub shares: ::prost::alloc::string::String,
    #[prost(string, tag = "11")]
    pub apy: ::prost::alloc::string::String,
    #[prost(string, tag = "12")]
    pub total_value_locked: ::prost::alloc::string::String,
    #[prost(string, tag = "13")]
    pub vault_address: ::prost::alloc::string::String,
    #[prost(string, tag = "14")]
    pub strategy_address: ::prost::alloc::string::String,
}
/// Kamino Multiply Program Events
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct MultiplyEvent {
    #[prost(string, tag = "1")]
    pub signature: ::prost::alloc::string::String,
    #[prost(uint64, tag = "2")]
    pub slot: u64,
    #[prost(message, optional, tag = "3")]
    pub timestamp: ::core::option::Option<::prost_types::Timestamp>,
    #[prost(string, tag = "4")]
    pub user: ::prost::alloc::string::String,
    /// open_position, close_position, adjust_leverage
    #[prost(string, tag = "5")]
    pub event_type: ::prost::alloc::string::String,
    #[prost(string, tag = "6")]
    pub position: ::prost::alloc::string::String,
    #[prost(string, tag = "7")]
    pub collateral_asset: ::prost::alloc::string::String,
    #[prost(string, tag = "8")]
    pub debt_asset: ::prost::alloc::string::String,
    #[prost(string, tag = "9")]
    pub collateral_amount: ::prost::alloc::string::String,
    #[prost(string, tag = "10")]
    pub debt_amount: ::prost::alloc::string::String,
    #[prost(string, tag = "11")]
    pub leverage: ::prost::alloc::string::String,
    #[prost(string, tag = "12")]
    pub liquidation_threshold: ::prost::alloc::string::String,
    #[prost(string, tag = "13")]
    pub health_factor: ::prost::alloc::string::String,
    #[prost(string, tag = "14")]
    pub position_address: ::prost::alloc::string::String,
}
