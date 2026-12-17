use std::collections::HashSet;

use crate::domain::{
    constants::{MAX_PLAYERS, MIN_PLAYERS},
    drink_allocation::DrinkAllocation,
    error::GameError,
    game::Game,
    game_state::GameState,
    ids::UserId,
};

pub fn validate_adding_player_to_game(game: &Game, user_id: &UserId) -> Result<(), GameError> {
    if game.get_game_state() != &GameState::Lobby {
        return Err(GameError::NotInLobby);
    }

    let already_joined = game
        .get_players()
        .iter()
        .any(|existing| existing.user_id() == user_id);

    if already_joined {
        return Err(GameError::DuplicatePlayer);
    }

    if game.get_players().len() >= MAX_PLAYERS {
        return Err(GameError::TooManyPlayers);
    }

    Ok(())
}

pub fn validate_start_game(game: &Game) -> Result<(), GameError> {
    if game.get_game_state() != &GameState::Lobby {
        return Err(GameError::InvalidGameStateToStartGame);
    }

    if game.get_players().len() < MIN_PLAYERS || game.get_players().len() > MAX_PLAYERS {
        return Err(GameError::InvalidPlayerCount);
    }

    Ok(())
}

pub fn validate_make_guess(game: &Game, caller_user_id: &UserId) -> Result<(), GameError> {
    if game.get_game_state() != &GameState::GameInProgress {
        return Err(GameError::InvalidGameStateToMakeAGuess);
    }

    let current_player = game.get_current_player()?;

    if current_player.user_id() != caller_user_id {
        return Err(GameError::NotYourTurn);
    }

    Ok(())
}

pub fn validate_assign_drinks(
    game: &Game,
    caller_user_id: &UserId,
    allocations: &[DrinkAllocation],
) -> Result<u16, GameError> {
    if allocations.is_empty() {
        return Err(GameError::EmptyAllocations);
    }

    if game.get_game_state() != &GameState::AwaitingDrinkAllocation {
        return Err(GameError::InvalidGameStateToAssignDrinks);
    }

    let current_player = game.get_current_player()?;

    if current_player.user_id() != caller_user_id {
        return Err(GameError::NotYourTurn);
    }

    let caller_in_allocations = allocations
        .iter()
        .all(|allocation| &allocation.user_id == caller_user_id);

    if caller_in_allocations {
        return Err(GameError::CallerInDrinkAllocations);
    }

    let all_players_exist = allocations.iter().all(|allocation| {
        game.get_players()
            .iter()
            .any(|player| player.user_id() == &allocation.user_id)
    });

    if !all_players_exist {
        return Err(GameError::PlayerNotFound);
    }

    let mut seen = HashSet::new();

    let has_duplicates = allocations
        .iter()
        .any(|allocation| !seen.insert(allocation.user_id));

    if has_duplicates {
        return Err(GameError::DuplicateDrinkAllocation);
    }

    let mut total: u16 = 0;

    for allocation in allocations {
        total = total
            .checked_add(allocation.amount)
            .ok_or(GameError::InvalidAllocationTotal)?;
    }

    if total != game.get_drinks_count() {
        return Err(GameError::InvalidAllocationTotal);
    }

    Ok(total)
}
