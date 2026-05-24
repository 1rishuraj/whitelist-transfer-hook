# Whitelist Transfer Hook

A Solana smart contract that implements token transfer restrictions using the SPL Token 2022 Transfer Hook interface. This program enables fine-grained access control by enforcing whitelist restrictions on token movements.

## Overview

This project demonstrates a production-ready implementation of the SPL Token 2022 Transfer Hook standard, allowing token issuers to control which addresses can transfer tokens. Only whitelisted addresses are permitted to send tokens that have this transfer hook enabled.

### Key Features

- ✅ **Whitelist-based Access Control** - Restrict transfers to only approved addresses
- ✅ **SPL Token 2022 Compatible** - Leverages the latest Solana token standards
- ✅ **Anchor Framework** - Built with Anchor for secure, maintainable Rust code
- ✅ **Configurable** - Easy management of whitelist entries
- ✅ **Tested** - Comprehensive test suite using LiteSVM

## Architecture

### Program Structure

```
programs/whitelist-transfer-hook-q2/
├── src/
│   ├── lib.rs              # Program entry point
│   ├── instructions.rs     # Instruction handlers
│   ├── state.rs            # Account structures
│   ├── error.rs            # Custom errors
│   ├── constants.rs        # Program constants
│   └── tests.rs            # Test suite
└── Cargo.toml              # Dependencies
```

## Core Instructions

### 1. `initialize_config`
Initializes the whitelist configuration account. This must be called before any other operations.

### 2. `add_to_whitelist`
Adds an address to the whitelist, allowing it to transfer tokens.

**Parameters:**
- `address` (Pubkey): The address to whitelist

### 3. `remove_from_whitelist`
Removes an address from the whitelist, preventing further transfers.

**Parameters:**
- `address` (Pubkey): The address to remove

### 4. `init_mint`
Creates a new SPL Token 2022 mint with this transfer hook enabled.

**Parameters:**
- `decimals` (u8): Token decimal places

### 5. `initialize_transfer_hook`
Sets up the transfer hook validation accounts and metadata.

### 6. `transfer_hook`
The core instruction that validates transfers against the whitelist. Called automatically by the SPL Token program during token transfers.

**Parameters:**
- `amount` (u64): The transfer amount being validated

## Technology Stack

- **Language**: Rust (98.5%) + TypeScript (1.5%)
- **Framework**: Anchor 1.0.2
- **Token Standard**: SPL Token 2022
- **Dependencies**:
  - `spl-transfer-hook-interface` - Transfer hook standard interface
  - `spl-token-2022` - Token program implementation
  - `spl-discriminator` - 8-byte discriminator management
  - `spl-tlv-account-resolution` - TLV account resolution

## Development

### Prerequisites

- Rust 1.70+
- Anchor CLI 0.29+
- Solana CLI 1.18+

### Building

```bash
anchor build
```

### Testing

```bash
anchor test
```

The test suite uses LiteSVM for fast, local testing without requiring a Solana cluster.

### Deployment

```bash
# For devnet
anchor deploy --provider.cluster devnet

# For mainnet-beta
anchor deploy --provider.cluster mainnet-beta
```

## Usage Example

### 1. Initialize Configuration

```bash
# Create the whitelist configuration account
anchor run initialize-config
```

### 2. Add Addresses to Whitelist

```bash
# Add a user to the whitelist
anchor run add-to-whitelist <USER_ADDRESS>
```

### 3. Create a Token with Transfer Hook

```bash
# Create a new mint with 6 decimals
anchor run init-mint 6

# Initialize the transfer hook
anchor run initialize-transfer-hook
```

### 4. Transfer Tokens

Once the transfer hook is active, any transfer attempts are automatically validated:
- Whitelisted addresses can transfer freely
- Non-whitelisted addresses cannot initiate transfers
- The hook is transparent to users with proper permissions

## Security Considerations

- **Access Control**: Only the config authority can modify the whitelist
- **Bump Seeds**: Uses bump seeds for secure PDA derivation
- **Overflow Checks**: Release builds include overflow checking
- **Type Safety**: Leverages Rust's type system for memory safety

## Account Structure

### Configuration Account
Stores:
- Authority (can manage whitelist)
- Whitelist entries (set of approved addresses)
- Bump seeds for PDA derivation

### Whitelist Entry Accounts
Individual accounts tracking:
- Address
- Whitelist status
- Associated metadata

## Error Handling

The program implements custom error codes for:
- Invalid authorization attempts
- Address not in whitelist
- Duplicate whitelist entries
- Invalid account states

## Contributing

Contributions are welcome! Please ensure:
1. Code follows Anchor best practices
2. All tests pass
3. New features include test coverage
4. Documentation is updated

## License

This project is open source. See LICENSE file for details.

## Resources

- [Anchor Documentation](https://www.anchor-lang.com/)
- [SPL Token 2022](https://github.com/solana-labs/solana-program-library/tree/master/token)
- [Transfer Hook Interface](https://github.com/solana-labs/solana-program-library/tree/master/token/transfer-hook)
- [Solana Developer Guide](https://docs.solana.com/developers)

## Support

For issues, questions, or suggestions, please open a GitHub issue or contact the maintainers.

---

**Program ID**: `6CyYvGzX6ettfnpNnHn4Jv1akq3x4g5cuTtjFzttxMEo`

Last Updated: May 2026