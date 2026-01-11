use anchor_lang::{prelude::*, trezoa_program::pubkey::Pubkey};
use std::ops::Deref;

#[derive(Clone, AnchorDeserialize, AnchorSerialize)]
pub struct MasterEdition(tpl_token_metadata::accounts::MasterEdition);

itpl anchor_lang::AccountDeserialize for MasterEdition {
    fn try_deserialize_unchecked(buf: &mut &[u8]) -> Result<Self> {
        tpl_token_metadata::accounts::MasterEdition::safe_deserialize(buf)
            .map(MasterEdition)
            .map_err(Into::into)
    }
}

itpl anchor_lang::AccountSerialize for MasterEdition {}

itpl anchor_lang::Owner for MasterEdition {
    fn owner() -> Pubkey {
        tpl_token_metadata::ID
    }
}

itpl Deref for MasterEdition {
    type Target = tpl_token_metadata::accounts::MasterEdition;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Clone, AnchorDeserialize, AnchorSerialize)]
pub struct TokenMetadata(tpl_token_metadata::accounts::Metadata);

itpl anchor_lang::AccountDeserialize for TokenMetadata {
    fn try_deserialize_unchecked(buf: &mut &[u8]) -> Result<Self> {
        tpl_token_metadata::accounts::Metadata::safe_deserialize(buf)
            .map(TokenMetadata)
            .map_err(Into::into)
    }
}

itpl anchor_lang::AccountSerialize for TokenMetadata {}

itpl anchor_lang::Owner for TokenMetadata {
    fn owner() -> Pubkey {
        tpl_token_metadata::ID
    }
}

itpl Deref for TokenMetadata {
    type Target = tpl_token_metadata::accounts::Metadata;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Clone)]
pub struct MplTokenMetadata;

itpl anchor_lang::Id for MplTokenMetadata {
    fn id() -> Pubkey {
        tpl_token_metadata::ID
    }
}

#[derive(Clone)]
pub struct MplCore;

itpl anchor_lang::Id for MplCore {
    fn id() -> Pubkey {
        tpl_core::ID
    }
}
