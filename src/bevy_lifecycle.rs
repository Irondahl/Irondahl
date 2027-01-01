//! Bevy lifecycle flow: start, load, character creation, quit, and death.
//!
//! This module owns only frontend orchestration. Game creation, loading,
//! validation, inheritance, and save-path rules remain in the existing model,
//! persistence, and game modules.

use crate::bevy_interactions;
use crate::bevy_presentation::{
    self, BevyScreenRoot, LifecycleTextField, NavigationState, ScreenId, SemanticInputQueue,
};
use crate::bevy_spatial;
use crate::content::CharacterPartContent;
use crate::game::validate_loaded_state;
use crate::game_paths::GamePaths;
use crate::input::InputEvent;
use crate::model::{create_inherited_state, create_new_state, GameState, WorldMode};
use crate::persistence::{character_save_path, find_save_files, load_game_with_metadata};
use crate::presentation::{
    CharacterPortraitLayerView, CharacterPortraitView, DeathView, FactionView, ItemView, ScreenView,
};
use bevy::app::OnAppExitSystems;
use bevy::ecs::system::SystemParam;
use bevy::input_focus::{FocusCause, FocusGained, InputFocus};
use bevy::prelude::*;
#[cfg(any(target_os = "android", test))]
use bevy::text::TextEdit;
use bevy::text::{EditableText, Justify, LineBreak, TextLayout};
use bevy::window::AppLifecycle;
#[cfg(target_os = "android")]
use std::collections::HashSet;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
#[cfg(target_os = "android")]
use verdandi::prelude::AudioController;

#[cfg(target_os = "android")]
#[derive(Resource, Default)]
struct AndroidLifecycleTextSync {
    focused: Option<Entity>,
    last_sent_text: String,
}

#[derive(Component)]
struct LifecycleCreationScreen;

#[derive(Component)]
struct LifecycleCreationContent;

#[derive(Component)]
struct LifecycleAppearanceTabStrip;

#[derive(Debug, Clone)]
struct SaveEntry {
    path: PathBuf,
    metadata: Option<crate::persistence::SaveMetadata>,
}

#[derive(Component, Clone, Copy)]
struct LoadScreenContent {
    root: Entity,
    rows: Entity,
    messages: Entity,
    footer: Entity,
}

#[derive(Component)]
struct LoadSaveRow {
    key: PathBuf,
    title: Entity,
    detail: Entity,
    load_button: Entity,
    load_label: Entity,
    export_button: Entity,
    export_label: Entity,
    delete_button: Entity,
    delete_label: Entity,
}

#[derive(Component)]
struct LoadEmptyState;

const SAVE_ACTIONS_PER_ENTRY: usize = 3;

fn save_load_action_index(save_index: usize) -> usize {
    save_index * SAVE_ACTIONS_PER_ENTRY
}

fn save_export_action_index(save_index: usize) -> usize {
    save_load_action_index(save_index) + 1
}

fn save_delete_action_index(save_index: usize) -> usize {
    save_load_action_index(save_index) + 2
}

fn save_import_action_index(lifecycle: &LifecycleState) -> usize {
    lifecycle.save_files.len() * SAVE_ACTIONS_PER_ENTRY
}

fn save_back_action_index(lifecycle: &LifecycleState) -> usize {
    save_import_action_index(lifecycle) + 1
}

fn delete_dialog_action_indices(lifecycle: &LifecycleState) -> (usize, usize) {
    let confirm = save_back_action_index(lifecycle) + 1;
    (confirm, confirm + 1)
}

fn session_action_dialog_indices(lifecycle: &LifecycleState) -> (usize, usize) {
    match lifecycle.phase {
        LifecyclePhase::Start => {
            let confirm = start_option_count(lifecycle);
            (confirm, confirm + 1)
        }
        LifecyclePhase::Load => delete_dialog_action_indices(lifecycle),
        _ => (1, 2),
    }
}

#[derive(Debug, Clone)]
enum PendingSessionAction {
    NewGame,
    LoadSave(PathBuf),
}

#[derive(Debug, Clone, Copy)]
enum SessionActionReturn {
    Gameplay,
    Start,
    Load,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LifecyclePhase {
    Start,
    Load,
    CreateCharacter,
    QuitConfirm,
    Death,
    Complete,
}

#[derive(Resource)]
pub(crate) struct LifecycleState {
    pub(crate) phase: LifecyclePhase,
    save_files: Vec<SaveEntry>,
    pending_delete_save: Option<PathBuf>,
    delete_return_selection: usize,
    pending_session_action: Option<PendingSessionAction>,
    session_action_return_selection: usize,
    session_action_return: SessionActionReturn,
    load_return_to_pause: bool,
    pub(crate) selected: usize,
    pub(crate) creation_tab: usize,
    pub(crate) world_name: String,
    pub(crate) character_first_name: String,
    pub(crate) character_last_name: String,
    /// Full resolved catalogue, including fixed non-selectable structural parts.
    appearance_catalogue: Vec<CharacterPartContent>,
    appearance_slots: Vec<CreationAppearanceSlot>,
    appearance_materials: BTreeMap<String, [u8; 3]>,
    selected_appearance_slot: usize,
    selected_appearance_category: usize,
    pub(crate) pending_state: Option<(GameState, PathBuf)>,
    pub(crate) session: Option<GameSession>,
    pub(crate) message: Option<String>,
    quit_variant: usize,
    quit_save_failed: bool,
    exit_save_completed: bool,
    skip_exit_save: bool,
    pending_exit: bool,
    pending_death_checkpoint: bool,
    suspend_checkpoint_completed: bool,
    dirty: bool,
    #[cfg(target_os = "android")]
    last_storage_poll: f32,
    #[cfg(target_os = "android")]
    processed_imports: HashSet<PathBuf>,
}

#[derive(Debug, Clone)]
struct CreationAppearanceSlot {
    name: String,
    selection: crate::content::CharacterPartSelection,
    parts: Vec<CharacterPartContent>,
    selected_part: usize,
}

impl Default for LifecycleState {
    fn default() -> Self {
        Self {
            phase: LifecyclePhase::Start,
            save_files: Vec::new(),
            pending_delete_save: None,
            delete_return_selection: 0,
            pending_session_action: None,
            session_action_return_selection: 0,
            session_action_return: SessionActionReturn::Load,
            load_return_to_pause: false,
            selected: 0,
            creation_tab: 0,
            world_name: "The Ashen Crown".to_string(),
            character_first_name: "Michael".to_string(),
            character_last_name: "Blackwood".to_string(),
            appearance_catalogue: Vec::new(),
            appearance_slots: Vec::new(),
            appearance_materials: BTreeMap::new(),
            selected_appearance_slot: 0,
            selected_appearance_category: 0,
            pending_state: None,
            session: None,
            message: None,
            quit_variant: 0,
            quit_save_failed: false,
            exit_save_completed: false,
            skip_exit_save: false,
            pending_exit: false,
            pending_death_checkpoint: false,
            suspend_checkpoint_completed: false,
            dirty: true,
            #[cfg(target_os = "android")]
            last_storage_poll: 0.0,
            #[cfg(target_os = "android")]
            processed_imports: HashSet::new(),
        }
    }
}

#[derive(Resource)]
pub(crate) struct GameSession {
    pub(crate) state: GameState,
    pub(crate) save_path: PathBuf,
}

pub(crate) fn install(app: &mut App) {
    app.init_resource::<LifecycleState>()
        .add_systems(Startup, initialize)
        .add_systems(
            Update,
            (
                lifecycle_input,
                refresh_storage,
                sync_character_field_values,
                render_if_dirty,
            )
                .chain(),
        )
        .add_observer(on_lifecycle_field_focus_gained)
        .add_systems(
            Last,
            save_pending_death_checkpoint.before(complete_pending_quit),
        )
        .add_systems(Last, complete_pending_quit.before(OnAppExitSystems))
        .add_systems(Last, save_on_app_exit.in_set(OnAppExitSystems))
        // Remove Crashview's sentinel after the exit checkpoint and before Android
        // finishes the Activity and deliberately terminates this process.
        .add_systems(
            Last,
            mark_crashview_clean_exit_on_app_exit
                .after(save_on_app_exit)
                .in_set(OnAppExitSystems),
        )
        .add_systems(
            Last,
            save_on_app_suspend
                .after(complete_pending_quit)
                .before(OnAppExitSystems),
        );

    #[cfg(target_os = "android")]
    app.init_resource::<AndroidLifecycleTextSync>()
        .add_systems(Update, sync_android_lifecycle_text_input)
        .add_systems(
            Last,
            finish_android_activity_on_app_exit
                .after(mark_crashview_clean_exit_on_app_exit)
                .in_set(OnAppExitSystems),
        );
}

fn initialize(mut lifecycle: ResMut<LifecycleState>) {
    lifecycle.refresh_saves();
}

fn save_pending_death_checkpoint(mut lifecycle: ResMut<LifecycleState>) {
    if !lifecycle.pending_death_checkpoint {
        return;
    }
    lifecycle.pending_death_checkpoint = false;

    let save_result = lifecycle
        .session
        .as_ref()
        .map(|session| crate::persistence::save_game(&session.save_path, &session.state));
    lifecycle.exit_save_completed = matches!(save_result.as_ref(), Some(Ok(())));
    lifecycle.message = match save_result {
        Some(Ok(())) => Some("Death recorded. The world has been saved.".to_string()),
        Some(Err(error)) => Some(format!("Death recorded, but the save failed: {error}")),
        None => None,
    };
    lifecycle.mark_dirty();
}

fn complete_pending_quit(
    mut lifecycle: ResMut<LifecycleState>,
    mut app_exit: MessageWriter<AppExit>,
    #[cfg(target_os = "android")] audio_controller: Res<AudioController>,
) {
    if !lifecycle.pending_exit {
        return;
    }
    lifecycle.pending_exit = false;

    if lifecycle.exit_save_completed {
        // A finalized death checkpoint already saved this exact life.
    } else if lifecycle.quit_save_failed {
        lifecycle.skip_exit_save = true;
    } else {
        let save_result = lifecycle
            .session
            .as_ref()
            .map(|session| crate::persistence::save_game(&session.save_path, &session.state));
        match save_result {
            Some(Ok(())) | None => lifecycle.exit_save_completed = true,
            Some(Err(error)) => {
                lifecycle.quit_save_failed = true;
                lifecycle.message = Some(format!(
                    "Could not save before quitting: {error}. Confirm again to quit without saving, or stay in the game and try again later."
                ));
                lifecycle.mark_dirty();
                return;
            }
        }
    }

    #[cfg(target_os = "android")]
    crate::bevy_audio_manager::silence_for_shutdown(&audio_controller);
    app_exit.write(AppExit::Success);
}

fn save_on_app_exit(mut app_exit: MessageReader<AppExit>, lifecycle: Res<LifecycleState>) {
    if app_exit.read().next().is_none()
        || lifecycle.exit_save_completed
        || lifecycle.skip_exit_save
        || lifecycle.suspend_checkpoint_completed
    {
        return;
    }

    let Some(session) = lifecycle.session.as_ref() else {
        return;
    };
    if let Err(error) = crate::persistence::save_game(&session.save_path, &session.state) {
        bevy::log::error!("Could not save the active life before application exit: {error}");
    }
}

// Android intentionally terminates the process after its Activity finishes.
// Remove Crashview's sentinel only for an explicit Bevy application exit, after
// the exit-save system has run and before the Android Activity is torn down.
fn mark_crashview_clean_exit_on_app_exit(mut app_exit: MessageReader<AppExit>) {
    if app_exit.read().next().is_some() {
        crashview::mark_clean_exit();
    }
}

fn save_on_app_suspend(
    mut app_lifecycle: MessageReader<AppLifecycle>,
    mut lifecycle: ResMut<LifecycleState>,
) {
    for event in app_lifecycle.read() {
        match event {
            AppLifecycle::WillResume => lifecycle.suspend_checkpoint_completed = false,
            AppLifecycle::WillSuspend => {
                if lifecycle.exit_save_completed
                    || lifecycle.skip_exit_save
                    || lifecycle.suspend_checkpoint_completed
                {
                    continue;
                }

                let save_result = lifecycle.session.as_ref().map(|session| {
                    crate::persistence::save_game(&session.save_path, &session.state)
                });
                match save_result {
                    Some(Ok(())) => {
                        lifecycle.suspend_checkpoint_completed = true;
                        if lifecycle.quit_save_failed {
                            lifecycle.quit_save_failed = false;
                            lifecycle.message = None;
                            lifecycle.mark_dirty();
                        } else if lifecycle.phase == LifecyclePhase::Death
                            && lifecycle.message.as_deref().is_some_and(|message| {
                                message.starts_with("Death recorded, but the save failed:")
                            })
                        {
                            lifecycle.exit_save_completed = true;
                            lifecycle.message =
                                Some("Death recorded. The world has been saved.".to_string());
                            lifecycle.mark_dirty();
                        }
                    }
                    Some(Err(error)) => {
                        bevy::log::error!(
                            "Could not checkpoint the active life before suspension: {error}"
                        );
                    }
                    None => {}
                }
            }
            AppLifecycle::Idle | AppLifecycle::Running | AppLifecycle::Suspended => {}
        }
    }
}

#[cfg(target_os = "android")]
fn refresh_storage(
    time: Res<Time>,
    navigation: Res<NavigationState>,
    mut lifecycle: ResMut<LifecycleState>,
) {
    if navigation.current_screen != Some(ScreenId::Lifecycle)
        || lifecycle.phase != LifecyclePhase::Load
    {
        return;
    }

    let elapsed = time.elapsed_secs();
    if elapsed - lifecycle.last_storage_poll < 0.5 {
        return;
    }
    lifecycle.last_storage_poll = elapsed;

    let paths = GamePaths::get();
    let entries = match std::fs::read_dir(&paths.save_imports_dir) {
        Ok(entries) => entries,
        Err(error) => {
            lifecycle.message = Some(format!("Could not inspect imported saves: {error}"));
            lifecycle.dirty = true;
            return;
        }
    };

    let mut changed = false;
    for entry in entries.flatten() {
        let source = entry.path();
        if !source.is_file()
            || source.extension().and_then(|value| value.to_str()) != Some("save")
            || lifecycle.processed_imports.contains(&source)
        {
            continue;
        }

        lifecycle.processed_imports.insert(source.clone());
        match crate::persistence::install_imported_save(&source) {
            Ok(target) => {
                let _ = std::fs::remove_file(&source);
                lifecycle.message = Some(format!(
                    "Imported save as {}.",
                    target.file_name().unwrap_or_default().to_string_lossy()
                ));
                changed = true;
            }
            Err(error) => {
                lifecycle.message = Some(format!("Could not import save: {error}"));
                lifecycle.dirty = true;
            }
        }
    }

    if changed {
        lifecycle.refresh_save_catalog();
    }
}

#[cfg(not(target_os = "android"))]
fn refresh_storage(
    _time: Res<Time>,
    _navigation: Res<NavigationState>,
    _lifecycle: ResMut<LifecycleState>,
) {
}

fn lifecycle_input(
    mut lifecycle: ResMut<LifecycleState>,
    mut navigation: ResMut<NavigationState>,
    mut input_queue: ResMut<SemanticInputQueue>,
    mut input_focus: ResMut<InputFocus>,
    mut gameplay: ResMut<crate::bevy_gameplay::GameplayMenuState>,
    mut runtime: ResMut<crate::bevy_gameplay::GameplayRuntimeState>,
    fields: Query<(Entity, &LifecycleTextField)>,
) {
    let events = std::mem::take(&mut input_queue.0);
    for event in events {
        match event {
            InputEvent::Up => move_selection(&mut lifecycle, &mut navigation, -1),
            InputEvent::Down => move_selection(&mut lifecycle, &mut navigation, 1),
            InputEvent::Home => set_selection(&mut lifecycle, &mut navigation, 0),
            InputEvent::End => {
                let max = max_selection(&lifecycle);
                set_selection(&mut lifecycle, &mut navigation, max);
            }
            InputEvent::SetSelection(index) => {
                set_selection(&mut lifecycle, &mut navigation, index);
            }
            InputEvent::Tab if lifecycle.phase == LifecyclePhase::CreateCharacter => {
                let next_tab = (lifecycle.creation_tab + 1) % 4;
                input_focus.clear();
                select_creation_tab(&mut lifecycle, &mut navigation, next_tab);
            }
            InputEvent::SelectTab(tab) if lifecycle.phase == LifecyclePhase::CreateCharacter => {
                input_focus.clear();
                if tab < 4 {
                    select_creation_tab(&mut lifecycle, &mut navigation, tab);
                } else {
                    select_creation_appearance_category(
                        &mut lifecycle,
                        &mut navigation,
                        tab.saturating_sub(4),
                    );
                }
            }
            InputEvent::Cancel => handle_cancel(&mut lifecycle, &mut navigation),
            InputEvent::Confirm if lifecycle.phase == LifecyclePhase::CreateCharacter => {
                let focused_field = input_focus
                    .get()
                    .and_then(|entity| fields.get(entity).ok().map(|(_, field)| field.index));
                if should_focus_creation_field(lifecycle.selected, focused_field) {
                    if let Some((entity, _)) = fields
                        .iter()
                        .find(|(_, field)| field.index == lifecycle.selected)
                    {
                        input_focus.set(entity, FocusCause::Navigated);
                    }
                } else {
                    // A focused field's submit action advances the creation flow.
                    // Clear focus before changing the selected field or tab so
                    // the Android bridge closes the keyboard instead of retaining
                    // a stale text target.
                    input_focus.clear();
                    if let Some(exit) = activate_selection(&mut lifecycle, &mut navigation) {
                        if exit {
                            lifecycle.pending_exit = true;
                            return;
                        }
                    }
                }
            }
            InputEvent::Confirm => {
                if let Some(exit) = activate_selection(&mut lifecycle, &mut navigation) {
                    if exit {
                        lifecycle.pending_exit = true;
                        return;
                    }
                }
            }
            _ => {}
        }
    }

    if lifecycle.load_return_to_pause
        && lifecycle.phase == LifecyclePhase::Complete
        && navigation.current_screen == Some(ScreenId::SpatialExploration)
    {
        crate::bevy_gameplay::open_pause(&mut gameplay, &mut runtime, &mut navigation);
        lifecycle.load_return_to_pause = false;
    }

    if lifecycle.phase != LifecyclePhase::CreateCharacter
        && input_focus
            .get()
            .is_some_and(|entity| fields.get(entity).is_ok())
    {
        input_focus.clear();
    }
}

fn should_focus_creation_field(selected: usize, focused_field: Option<usize>) -> bool {
    selected < 3 && focused_field != Some(selected)
}

#[cfg(any(target_os = "android", test))]
fn replace_text_snapshot(field: &mut EditableText, text: &str) {
    // Native Android input sends the entire current value, not an insertion delta.
    // Replace the buffer directly so Parley never inserts a full snapshot at a stale cursor.
    // Bevy 0.20's clear() also queues a cursor-to-start edit; direct replacement
    // makes that edit obsolete, so replace it with the required cursor-to-end edit.
    field.clear();
    field.editor.set_text(text);
    field.pending_edits.clear();
    field.queue_edit(TextEdit::TextEnd(false));
}

#[cfg(target_os = "android")]
fn sync_android_lifecycle_text_input(
    lifecycle: Res<LifecycleState>,
    mut input_focus: ResMut<InputFocus>,
    mut sync: ResMut<AndroidLifecycleTextSync>,
    mut input_queue: ResMut<SemanticInputQueue>,
    mut fields: Query<(Entity, &mut EditableText), With<LifecycleTextField>>,
) {
    let focused = if lifecycle.phase == LifecyclePhase::CreateCharacter {
        input_focus
            .get()
            .filter(|entity| fields.get(*entity).is_ok())
    } else {
        None
    };

    if sync.focused != focused {
        sync.focused = focused;
        if let Some(entity) = focused {
            if let Ok((_, field)) = fields.get(entity) {
                sync.last_sent_text = field.value().to_string();
                bevy_presentation::android_set_text_input_target(Some(0), &sync.last_sent_text);
            }
        } else {
            sync.last_sent_text.clear();
            bevy_presentation::android_set_text_input_target(None, "");
        }
        return;
    }

    let Some(entity) = focused else {
        return;
    };
    let Ok((_, mut field)) = fields.get_mut(entity) else {
        return;
    };

    for event in bevy_presentation::android_take_text_input_events(0) {
        match event {
            bevy_presentation::AndroidTextInputEvent::Changed(text) => {
                let text = text
                    .chars()
                    .filter(|character| !character.is_control())
                    .collect::<String>();

                if field.value() != &text {
                    replace_text_snapshot(&mut field, &text);
                }
                sync.last_sent_text = text;
            }
            bevy_presentation::AndroidTextInputEvent::Submitted => {
                input_queue.0.push(InputEvent::Confirm);
            }
            bevy_presentation::AndroidTextInputEvent::Dismissed => {
                input_focus.clear();
                sync.focused = None;
                sync.last_sent_text.clear();
            }
        }
    }
}

fn sync_character_field_values(
    mut lifecycle: ResMut<LifecycleState>,
    fields: Query<(&EditableText, &LifecycleTextField), Changed<EditableText>>,
) {
    if lifecycle.phase != LifecyclePhase::CreateCharacter {
        return;
    }

    for (field, marker) in &fields {
        let value = field.value().to_string();
        match marker.index {
            0 if lifecycle.world_name != value => lifecycle.world_name = value,
            1 if lifecycle.character_first_name != value => lifecycle.character_first_name = value,
            2 if lifecycle.character_last_name != value => lifecycle.character_last_name = value,
            _ => {}
        }
    }
}

fn on_lifecycle_field_focus_gained(
    trigger: On<FocusGained>,
    fields: Query<&LifecycleTextField>,
    mut lifecycle: ResMut<LifecycleState>,
    mut navigation: ResMut<NavigationState>,
) {
    if lifecycle.phase != LifecyclePhase::CreateCharacter {
        return;
    }

    let Ok(field) = fields.get(trigger.event_target()) else {
        return;
    };

    lifecycle.selected = field.index;
    lifecycle.creation_tab = creation_tab_for_field(field.index);
    navigation.current_screen = Some(ScreenId::Lifecycle);
    navigation.selected = field.index;
}

fn max_selection(lifecycle: &LifecycleState) -> usize {
    if lifecycle.pending_session_action.is_some() {
        return session_action_dialog_indices(lifecycle).1;
    }
    match lifecycle.phase {
        LifecyclePhase::Start => start_option_count(lifecycle).saturating_sub(1),
        LifecyclePhase::Load => {
            if lifecycle.pending_delete_save.is_some() {
                delete_dialog_action_indices(lifecycle).1
            } else {
                save_back_action_index(lifecycle)
            }
        }
        LifecyclePhase::CreateCharacter => {
            creation_selection_bounds_with_materials(
                lifecycle.creation_tab,
                lifecycle.appearance_slots.len(),
                creation_material_names(lifecycle).len(),
            )
            .1
        }
        LifecyclePhase::QuitConfirm => 1,
        LifecyclePhase::Death => 2,
        LifecyclePhase::Complete => 0,
    }
}

fn min_selection(lifecycle: &LifecycleState) -> usize {
    if lifecycle.pending_session_action.is_some() {
        return session_action_dialog_indices(lifecycle).0;
    }
    match lifecycle.phase {
        LifecyclePhase::Load if lifecycle.pending_delete_save.is_some() => {
            delete_dialog_action_indices(lifecycle).0
        }
        LifecyclePhase::CreateCharacter => {
            creation_selection_bounds_with_materials(
                lifecycle.creation_tab,
                lifecycle.appearance_slots.len(),
                creation_material_names(lifecycle).len(),
            )
            .0
        }
        _ => 0,
    }
}

#[cfg(test)]
fn creation_selection_bounds(tab: usize, appearance_slot_count: usize) -> (usize, usize) {
    creation_selection_bounds_with_materials(tab, appearance_slot_count, 0)
}

fn creation_selection_bounds_with_materials(
    tab: usize,
    appearance_slot_count: usize,
    material_count: usize,
) -> (usize, usize) {
    match tab {
        0 => (0, 0),
        1 => (1, 2),
        2 => {
            let control_count = appearance_slot_count
                .saturating_add(material_count)
                .saturating_mul(2);
            if control_count == 0 {
                (3, 3)
            } else {
                (3, 2 + control_count)
            }
        }
        _ => (7, 8),
    }
}

fn creation_tab_for_field(index: usize) -> usize {
    if index == 0 {
        0
    } else {
        1
    }
}

fn select_creation_tab(
    lifecycle: &mut LifecycleState,
    navigation: &mut NavigationState,
    tab: usize,
) {
    if tab >= 4 {
        return;
    }
    lifecycle.creation_tab = tab;
    let default_selection = creation_selection_bounds_with_materials(
        tab,
        lifecycle.appearance_slots.len(),
        creation_material_names(lifecycle).len(),
    )
    .0;
    lifecycle.selected = if tab == 2 {
        visible_creation_selection_indices(lifecycle)
            .first()
            .copied()
            .unwrap_or(default_selection)
    } else {
        default_selection
    };
    navigation.selected = lifecycle.selected;
    lifecycle.dirty = true;
}

fn creation_material_names(lifecycle: &LifecycleState) -> Vec<String> {
    crate::character_appearance::selectable_material_ids(&lifecycle.appearance_catalogue)
}

fn default_appearance_materials(lifecycle: &LifecycleState) -> BTreeMap<String, [u8; 3]> {
    creation_material_names(lifecycle)
        .into_iter()
        .map(|material| {
            let colour = crate::character_appearance::default_material_colour(&material);
            (material, colour)
        })
        .collect()
}

fn creation_appearance_slots(parts: Vec<CharacterPartContent>) -> Vec<CreationAppearanceSlot> {
    let mut slots = crate::character_appearance::selectable_player_appearance_groups(&parts)
        .into_iter()
        .map(|(name, selection, parts)| CreationAppearanceSlot {
            name,
            selection,
            parts,
            selected_part: 0,
        })
        .collect::<Vec<_>>();
    slots.sort_by(|left, right| {
        crate::bevy_interactions::portrait_slot_order_rank(&left.name)
            .cmp(&crate::bevy_interactions::portrait_slot_order_rank(
                &right.name,
            ))
            .then_with(|| left.name.cmp(&right.name))
            .then_with(|| {
                let rank = |selection| match selection {
                    crate::content::CharacterPartSelection::Appearance => 0,
                    crate::content::CharacterPartSelection::SpatialAppearance => 1,
                    _ => 2,
                };
                rank(left.selection).cmp(&rank(right.selection))
            })
    });
    slots
}

fn cycle_appearance_part(lifecycle: &mut LifecycleState, direction: isize) {
    let Some(slot) = lifecycle
        .appearance_slots
        .get_mut(lifecycle.selected_appearance_slot)
    else {
        return;
    };
    let choice_count = crate::character_appearance::player_appearance_choice_count(
        &slot.name,
        slot.selection,
        slot.parts.len(),
    );
    if choice_count == 0 {
        return;
    }
    slot.selected_part =
        (slot.selected_part as isize + direction).rem_euclid(choice_count as isize) as usize;
    lifecycle.dirty = true;
}

fn cycle_appearance_material(lifecycle: &mut LifecycleState, material: &str, direction: isize) {
    let palette = crate::character_appearance::material_palette(material);
    if palette.is_empty() {
        return;
    }
    let current = crate::character_appearance::normalize_material_colour(
        material,
        lifecycle
            .appearance_materials
            .get(material)
            .copied()
            .unwrap_or_else(|| crate::character_appearance::default_material_colour(material)),
    );
    let selected = palette
        .iter()
        .position(|(_, colour)| *colour == current)
        .unwrap_or(0);
    let next = (selected as isize + direction).rem_euclid(palette.len() as isize) as usize;
    lifecycle
        .appearance_materials
        .insert(material.to_string(), palette[next].1);
    lifecycle.dirty = true;
}

fn material_colour_label(material: &str, colour: [u8; 3]) -> String {
    let colour = crate::character_appearance::normalize_material_colour(material, colour);
    crate::character_appearance::material_palette(material)
        .iter()
        .find(|(_, candidate)| *candidate == colour)
        .map(|(name, _)| (*name).to_string())
        .unwrap_or_else(|| format!("#{:02X}{:02X}{:02X}", colour[0], colour[1], colour[2]))
}

fn apply_selected_character_appearance(lifecycle: &LifecycleState, state: &mut GameState) {
    let selected_parts = selected_appearance_part_ids(lifecycle);
    if !selected_parts.is_empty() {
        state.character.appearance_parts = selected_parts;
    }
    state.character.appearance_materials = lifecycle.appearance_materials.clone();
}

fn selected_appearance_part_ids(lifecycle: &LifecycleState) -> Vec<String> {
    lifecycle
        .appearance_slots
        .iter()
        .filter_map(|slot| {
            slot.parts
                .get(slot.selected_part)
                .map(|part| part.id.clone())
                .or_else(|| {
                    (slot.selection == crate::content::CharacterPartSelection::Appearance
                        && slot.selected_part == slot.parts.len()
                        && !slot.parts.is_empty()
                        && crate::character_appearance::appearance_slot_has_none_choice(&slot.name))
                    .then(|| crate::character_appearance::appearance_slot_none_id(&slot.name))
                })
        })
        .collect()
}

fn set_selection(
    lifecycle: &mut LifecycleState,
    navigation: &mut NavigationState,
    selected: usize,
) {
    lifecycle.selected = selected.clamp(min_selection(lifecycle), max_selection(lifecycle));
    navigation.selected = lifecycle.selected;
}

fn move_selection(
    lifecycle: &mut LifecycleState,
    navigation: &mut NavigationState,
    direction: isize,
) {
    if lifecycle.phase == LifecyclePhase::CreateCharacter && lifecycle.creation_tab == 2 {
        let visible = visible_creation_selection_indices(lifecycle);
        if visible.is_empty() {
            return;
        }
        let current = visible
            .iter()
            .position(|index| *index == lifecycle.selected);
        let current = current.unwrap_or(if direction < 0 { visible.len() - 1 } else { 0 });
        let next = (current as isize + direction).clamp(0, visible.len().saturating_sub(1) as isize)
            as usize;
        set_selection(lifecycle, navigation, visible[next]);
        return;
    }

    let min = min_selection(lifecycle);
    let max = max_selection(lifecycle);
    let selected =
        (lifecycle.selected as isize + direction).clamp(min as isize, max as isize) as usize;
    set_selection(lifecycle, navigation, selected);
}

fn load_save(lifecycle: &mut LifecycleState, path: PathBuf) {
    match load_game_with_metadata(&path) {
        Ok(loaded) => {
            lifecycle.load_return_to_pause = false;
            let state = loaded.game;
            let mut warnings = validate_loaded_state(&state);
            let active_mods = crate::mod_manager::active_mods();
            for dependency in &loaded.mod_dependencies {
                match active_mods
                    .iter()
                    .find(|item| item.manifest.id == dependency.id)
                {
                    None => warnings.push(format!(
                        "Missing mod: {} ({}) version {}.",
                        dependency.name, dependency.id, dependency.version
                    )),
                    Some(item) if !item.enabled => warnings.push(format!(
                        "Required mod is disabled: {} ({}) version {}.",
                        dependency.name, dependency.id, dependency.version
                    )),
                    Some(item) if item.manifest.version != dependency.version => {
                        warnings.push(format!(
                            "Mod version mismatch: {} ({}) save={} installed={}.",
                            dependency.name,
                            dependency.id,
                            dependency.version,
                            item.manifest.version
                        ))
                    }
                    Some(_) => {}
                }
            }

            // Preserve the exact selected path, including imported saves that
            // received a collision-safe alternate filename.
            lifecycle.pending_state = Some((state, path));
            lifecycle.message = if warnings.is_empty() {
                None
            } else {
                Some(format!(
                    "Save has warnings. Confirm to continue at your own responsibility:\n{}",
                    warnings.join("\n")
                ))
            };
            if warnings.is_empty() {
                lifecycle.finish_loading();
            } else {
                lifecycle.phase = LifecyclePhase::Complete;
                lifecycle.selected = 0;
            }
            lifecycle.dirty = true;
        }
        Err(error) => {
            lifecycle.message = Some(format!("Could not load save: {error}"));
            lifecycle.dirty = true;
        }
    }
}

fn confirm_delete_save(lifecycle: &mut LifecycleState) {
    let Some(path) = lifecycle.pending_delete_save.take() else {
        return;
    };
    let Some(index) = lifecycle
        .save_files
        .iter()
        .position(|save| save.path == path)
    else {
        lifecycle.message = Some("The selected save is no longer available.".to_string());
        lifecycle.dirty = true;
        return;
    };
    let title = save_title(&lifecycle.save_files[index]);

    match std::fs::remove_file(&path) {
        Ok(()) => {
            lifecycle.save_files.remove(index);
            lifecycle.selected = if lifecycle.save_files.is_empty() {
                save_import_action_index(lifecycle)
            } else {
                save_load_action_index(index.min(lifecycle.save_files.len() - 1))
            };
            lifecycle.message = Some(format!("Deleted save for {title}."));
        }
        Err(error) => {
            lifecycle.selected = lifecycle.delete_return_selection;
            lifecycle.message = Some(format!("Could not delete save: {error}"));
        }
    }
    lifecycle.dirty = true;
}

fn activate_selection(
    lifecycle: &mut LifecycleState,
    navigation: &mut NavigationState,
) -> Option<bool> {
    if lifecycle.pending_session_action.is_some() {
        let (confirm, _) = session_action_dialog_indices(lifecycle);
        if lifecycle.selected == confirm {
            lifecycle.confirm_session_action(navigation);
        } else {
            lifecycle.cancel_session_action_confirmation(navigation);
        }
        return None;
    }
    match lifecycle.phase {
        LifecyclePhase::Start => {
            if lifecycle.selected == 0 {
                if lifecycle.session.is_some() {
                    lifecycle.request_new_game_confirmation(navigation, false);
                } else {
                    lifecycle.start_new_game(navigation);
                }
            } else if start_has_load(lifecycle) && lifecycle.selected == 1 {
                lifecycle.start_load_game(navigation);
            } else if lifecycle.selected == start_developer_tools_index(lifecycle) {
                navigation.open_screen(ScreenId::DeveloperTools);
                return None;
            } else if lifecycle.selected == start_options_index(lifecycle) {
                navigation.open_screen(ScreenId::Options);
                return None;
            } else {
                return Some(true);
            }
        }
        LifecyclePhase::Load => {
            if lifecycle.pending_delete_save.is_some() {
                let (confirm, cancel) = delete_dialog_action_indices(lifecycle);
                if lifecycle.selected == confirm {
                    confirm_delete_save(lifecycle);
                } else if lifecycle.selected == cancel {
                    lifecycle.pending_delete_save = None;
                    lifecycle.selected = lifecycle.delete_return_selection;
                    lifecycle.message = None;
                    lifecycle.dirty = true;
                }
            } else {
                let import_index = save_import_action_index(lifecycle);
                let back_index = save_back_action_index(lifecycle);
                if lifecycle.selected == back_index {
                    return_from_load_menu(lifecycle, navigation);
                    return None;
                } else if lifecycle.selected == import_index {
                    import_save(lifecycle);
                } else {
                    let save_index = lifecycle.selected / SAVE_ACTIONS_PER_ENTRY;
                    let action = lifecycle.selected % SAVE_ACTIONS_PER_ENTRY;
                    if let Some(save) = lifecycle.save_files.get(save_index).cloned() {
                        match action {
                            0 if lifecycle.session.is_some() => {
                                lifecycle.request_load_confirmation(navigation, save.path);
                            }
                            0 => load_save(lifecycle, save.path),
                            1 => export_save(lifecycle, &save.path),
                            2 => {
                                lifecycle.delete_return_selection = lifecycle.selected;
                                lifecycle.pending_delete_save = Some(save.path);
                                lifecycle.message = None;
                                lifecycle.selected = delete_dialog_action_indices(lifecycle).1;
                                lifecycle.dirty = true;
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        LifecyclePhase::CreateCharacter => match (lifecycle.creation_tab, lifecycle.selected) {
            (0, 0) => select_creation_tab(lifecycle, navigation, 1),
            (1, 1) => set_selection(lifecycle, navigation, 2),
            (1, 2) => select_creation_tab(lifecycle, navigation, 2),
            (2, selection)
                if (3..3 + lifecycle
                    .appearance_slots
                    .len()
                    .saturating_add(creation_material_names(lifecycle).len())
                    .saturating_mul(2))
                    .contains(&selection) =>
            {
                let control = selection - 3;
                let appearance_control_count = lifecycle.appearance_slots.len().saturating_mul(2);
                if control < appearance_control_count {
                    let slot_index = control / 2;
                    lifecycle.selected_appearance_slot = slot_index;
                    cycle_appearance_part(lifecycle, if control % 2 == 0 { -1 } else { 1 });
                } else {
                    let material_index = (control - appearance_control_count) / 2;
                    if let Some(material) = creation_material_names(lifecycle).get(material_index) {
                        cycle_appearance_material(
                            lifecycle,
                            material,
                            if control % 2 == 0 { -1 } else { 1 },
                        );
                    }
                }
            }
            (3, 7) => lifecycle.create_character(),
            (3, 8) => handle_cancel(lifecycle, navigation),
            _ => {}
        },
        LifecyclePhase::QuitConfirm => {
            if lifecycle.selected == 0 {
                return Some(true);
            }
            lifecycle.cancel_quit_confirmation(navigation);
        }
        LifecyclePhase::Death => match lifecycle.selected {
            0 => {
                lifecycle.create_character();
                lifecycle.message =
                    Some("A new world begins. The old world remains behind.".to_string());
            }
            1 => lifecycle.inherit_character(),
            2 => return Some(true),
            _ => {}
        },
        LifecyclePhase::Complete => {
            if lifecycle.pending_state.is_some() {
                lifecycle.finish_loading();
            } else {
                return Some(true);
            }
        }
    }
    navigation.current_screen = Some(ScreenId::Lifecycle);
    navigation.selected = lifecycle.selected;
    None
}

#[cfg(target_os = "android")]
fn request_android_game_exit() {
    let Some(app) = bevy::android::ANDROID_APP.get().cloned() else {
        bevy::log::warn!("Could not request Android game exit: Android app handle is unavailable");
        return;
    };
    let java_app = app.clone();
    app.run_on_java_main_thread(Box::new(move || {
        let vm = unsafe { jni::JavaVM::from_raw(java_app.vm_as_ptr().cast()) };
        if let Err(error) = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
            let raw_activity = java_app.activity_as_ptr() as jni::sys::jobject;
            let activity = unsafe {
                env.as_cast_raw::<jni::refs::Global<jni::objects::JObject>>(&raw_activity)?
            };
            env.call_method(
                activity.as_ref(),
                jni::jni_str!("requestGameExit"),
                jni::jni_sig!("()V"),
                &[],
            )?;
            Ok(())
        }) {
            bevy::log::warn!("Could not request Android game exit: {error}");
        }
    }));
}

#[cfg(target_os = "android")]
fn finish_android_activity_on_app_exit(mut app_exit: MessageReader<AppExit>) {
    if app_exit.read().next().is_some() {
        request_android_game_exit();
    }
}

fn return_from_load_menu(lifecycle: &mut LifecycleState, navigation: &mut NavigationState) {
    if lifecycle.load_return_to_pause && lifecycle.session.is_some() {
        lifecycle.phase = LifecyclePhase::Complete;
        lifecycle.selected = 0;
        lifecycle.message = None;
        lifecycle.pending_state = None;
        navigation.return_screen = None;
        navigation.current_screen = Some(ScreenId::SpatialExploration);
        navigation.selected = 0;
        lifecycle.dirty = false;
    } else {
        lifecycle.load_return_to_pause = false;
        lifecycle.phase = LifecyclePhase::Start;
        lifecycle.selected = 0;
        lifecycle.message = None;
        lifecycle.pending_state = None;
        navigation.return_screen = None;
        navigation.current_screen = Some(ScreenId::Lifecycle);
        navigation.selected = 0;
        lifecycle.dirty = true;
    }
}

fn handle_cancel(lifecycle: &mut LifecycleState, navigation: &mut NavigationState) {
    if lifecycle.pending_session_action.is_some() {
        lifecycle.cancel_session_action_confirmation(navigation);
        return;
    }
    if lifecycle.phase == LifecyclePhase::Load && lifecycle.pending_delete_save.is_some() {
        lifecycle.pending_delete_save = None;
        lifecycle.selected = lifecycle.delete_return_selection;
        lifecycle.message = None;
        lifecycle.dirty = true;
        navigation.selected = lifecycle.selected;
        return;
    }

    match lifecycle.phase {
        LifecyclePhase::Start => lifecycle.start_quit_confirmation(navigation, None),
        LifecyclePhase::Load => return_from_load_menu(lifecycle, navigation),
        LifecyclePhase::CreateCharacter => {
            lifecycle.phase = LifecyclePhase::Start;
            lifecycle.creation_tab = 0;
            lifecycle.selected = 0;
            lifecycle.pending_delete_save = None;
            lifecycle.message = None;
            navigation.return_screen = None;
            navigation.current_screen = Some(ScreenId::Lifecycle);
            navigation.selected = 0;
            lifecycle.dirty = true;
        }
        LifecyclePhase::QuitConfirm => lifecycle.cancel_quit_confirmation(navigation),
        LifecyclePhase::Death => {
            lifecycle.phase = LifecyclePhase::Start;
            lifecycle.selected = 0;
            lifecycle.message = None;
            navigation.return_screen = None;
            navigation.current_screen = Some(ScreenId::Lifecycle);
            navigation.selected = 0;
            lifecycle.dirty = true;
        }
        LifecyclePhase::Complete => {}
    }
}

fn available_save_files() -> Vec<SaveEntry> {
    let paths = GamePaths::get();
    find_save_files(&paths.saves_dir)
        .unwrap_or_default()
        .into_iter()
        .map(|path| SaveEntry {
            metadata: crate::persistence::read_save_metadata(&path).ok(),
            path,
        })
        .collect()
}

/// The Load screen remains available without existing saves because it also
/// owns save import.
pub(crate) fn load_screen_available() -> bool {
    true
}

fn save_title(save: &SaveEntry) -> String {
    save.metadata
        .as_ref()
        .map(|metadata| metadata.character_display_name.clone())
        .unwrap_or_else(|| {
            save.path
                .file_name()
                .map(|value| value.to_string_lossy().to_string())
                .unwrap_or_else(|| save.path.display().to_string())
        })
}

fn save_detail(save: &SaveEntry) -> String {
    save.metadata
        .as_ref()
        .map(|metadata| metadata.details_line())
        .unwrap_or_else(|| "Save metadata unavailable.".to_string())
}

fn import_save(lifecycle: &mut LifecycleState) {
    #[cfg(not(target_os = "android"))]
    {
        let Some(source) = rfd::FileDialog::new()
            .set_title("Import a save")
            .add_filter("Irondahl saves", &["gz", "json", "save"])
            .pick_file()
        else {
            lifecycle.message = Some("Save import cancelled.".to_string());
            lifecycle.dirty = true;
            return;
        };

        match crate::persistence::install_imported_save(&source) {
            Ok(target) => {
                lifecycle.message = Some(format!(
                    "Imported save as {}.",
                    target.file_name().unwrap_or_default().to_string_lossy()
                ));
                lifecycle.refresh_save_catalog();
            }
            Err(error) => {
                lifecycle.message = Some(format!("Could not import save: {error}"));
                lifecycle.dirty = true;
            }
        }
    }

    #[cfg(target_os = "android")]
    {
        if android_request_storage_import("saves") {
            lifecycle.message =
                Some("Choose a save file in the Android document picker.".to_string());
        } else {
            lifecycle.message = Some("The Android document picker is unavailable.".to_string());
        }
        lifecycle.dirty = true;
    }
}

fn export_save(lifecycle: &mut LifecycleState, source: &Path) {
    if let Err(error) = crate::persistence::validate_save(source) {
        lifecycle.message = Some(format!("Could not export invalid save: {error}"));
        lifecycle.dirty = true;
        return;
    }

    let file_name = source
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "irondahl_save.json.gz".to_string());

    #[cfg(not(target_os = "android"))]
    {
        let Some(destination) = rfd::FileDialog::new()
            .set_title("Export save")
            .set_file_name(&file_name)
            .save_file()
        else {
            lifecycle.message = Some("Save export cancelled.".to_string());
            lifecycle.dirty = true;
            return;
        };

        match crate::persistence::export_save(source, &destination) {
            Ok(()) => {
                lifecycle.message = Some(format!("Exported save to {}.", destination.display()));
            }
            Err(error) => {
                lifecycle.message = Some(format!("Could not export save: {error}"));
            }
        }
    }

    #[cfg(target_os = "android")]
    {
        if android_request_storage_export(source, &file_name, "application/gzip") {
            lifecycle.message = Some("Choose a destination for the save export.".to_string());
        } else {
            lifecycle.message = Some("The Android document picker is unavailable.".to_string());
        }
    }
    lifecycle.dirty = true;
}

#[cfg(target_os = "android")]
fn android_request_storage_import(kind: &str) -> bool {
    let Some(app) = bevy::android::ANDROID_APP.get().cloned() else {
        return false;
    };
    let kind = kind.to_owned();
    let java_app = app.clone();
    app.run_on_java_main_thread(Box::new(move || {
        let vm = unsafe { jni::JavaVM::from_raw(java_app.vm_as_ptr().cast()) };
        if let Err(error) = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
            let raw_activity = java_app.activity_as_ptr() as jni::sys::jobject;
            let activity = unsafe {
                env.as_cast_raw::<jni::refs::Global<jni::objects::JObject>>(&raw_activity)?
            };
            let value = env.new_string(&kind)?;
            env.call_method(
                activity.as_ref(),
                jni::jni_str!("requestStorageImport"),
                jni::jni_sig!("(Ljava/lang/String;)V"),
                &[jni::JValue::from(&value)],
            )?;
            Ok(())
        }) {
            bevy::log::warn!("Could not open Android document picker: {error}");
        }
    }));
    true
}

#[cfg(target_os = "android")]
pub(crate) fn android_request_storage_export(
    source: &Path,
    file_name: &str,
    mime_type: &str,
) -> bool {
    let Some(app) = bevy::android::ANDROID_APP.get().cloned() else {
        return false;
    };
    let source = source.to_string_lossy().to_string();
    let file_name = file_name.to_owned();
    let mime_type = mime_type.to_owned();
    let java_app = app.clone();
    app.run_on_java_main_thread(Box::new(move || {
        let vm = unsafe { jni::JavaVM::from_raw(java_app.vm_as_ptr().cast()) };
        if let Err(error) = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
            let raw_activity = java_app.activity_as_ptr() as jni::sys::jobject;
            let activity = unsafe {
                env.as_cast_raw::<jni::refs::Global<jni::objects::JObject>>(&raw_activity)?
            };
            let source = env.new_string(&source)?;
            let file_name = env.new_string(&file_name)?;
            let mime_type = env.new_string(&mime_type)?;
            env.call_method(
                activity.as_ref(),
                jni::jni_str!("requestStorageExport"),
                jni::jni_sig!("(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),
                &[
                    jni::JValue::from(&source),
                    jni::JValue::from(&file_name),
                    jni::JValue::from(&mime_type),
                ],
            )?;
            Ok(())
        }) {
            bevy::log::warn!("Could not open Android export picker: {error}");
        }
    }));
    true
}

fn start_option_count(lifecycle: &LifecycleState) -> usize {
    start_action_visuals(start_has_load(lifecycle)).len()
}

fn start_has_load(_lifecycle: &LifecycleState) -> bool {
    load_screen_available()
}

fn start_developer_tools_index(lifecycle: &LifecycleState) -> usize {
    if start_has_load(lifecycle) {
        2
    } else {
        1
    }
}

fn start_options_index(lifecycle: &LifecycleState) -> usize {
    start_developer_tools_index(lifecycle) + 1
}

impl LifecycleState {
    fn effective_world_name(&self) -> &str {
        if self.world_name.trim().is_empty() {
            "The Ashen Crown"
        } else {
            self.world_name.trim()
        }
    }

    fn effective_character_name(&self) -> String {
        self.composed_character_name("Michael")
    }

    fn effective_heir_name(&self) -> String {
        self.composed_character_name("Heir")
    }

    fn composed_character_name(&self, default_first_name: &str) -> String {
        let first_name = self.character_first_name.trim();
        let first_name = if first_name.is_empty() {
            default_first_name
        } else {
            first_name
        };
        let last_name = self.character_last_name.trim();
        if last_name.is_empty() {
            first_name.to_string()
        } else {
            format!("{first_name} {last_name}")
        }
    }

    pub(crate) fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub(crate) fn record_death(&mut self) {
        self.phase = LifecyclePhase::Death;
        self.selected = 0;
        self.pending_exit = false;
        self.pending_death_checkpoint = true;
        self.exit_save_completed = false;
        self.message = None;
        self.mark_dirty();
    }

    pub(crate) fn request_new_game_confirmation(
        &mut self,
        navigation: &mut NavigationState,
        return_to_gameplay: bool,
    ) {
        self.pending_session_action = Some(PendingSessionAction::NewGame);
        self.session_action_return_selection = 0;
        self.session_action_return = if return_to_gameplay {
            SessionActionReturn::Gameplay
        } else {
            SessionActionReturn::Start
        };
        self.selected = session_action_dialog_indices(self).1;
        self.message = None;
        navigation.return_screen = return_to_gameplay.then_some(ScreenId::SpatialExploration);
        navigation.current_screen = Some(ScreenId::Lifecycle);
        navigation.selected = self.selected;
        self.dirty = true;
    }

    fn request_load_confirmation(&mut self, navigation: &mut NavigationState, path: PathBuf) {
        self.pending_session_action = Some(PendingSessionAction::LoadSave(path));
        self.session_action_return_selection = self.selected;
        self.session_action_return = SessionActionReturn::Load;
        self.selected = session_action_dialog_indices(self).1;
        self.message = None;
        navigation.return_screen = None;
        navigation.current_screen = Some(ScreenId::Lifecycle);
        navigation.selected = self.selected;
        self.dirty = true;
    }

    fn cancel_session_action_confirmation(&mut self, navigation: &mut NavigationState) {
        self.pending_session_action = None;
        navigation.return_screen = None;
        match self.session_action_return {
            SessionActionReturn::Gameplay => {
                self.phase = LifecyclePhase::Complete;
                self.selected = 0;
                navigation.current_screen = Some(ScreenId::SpatialExploration);
                navigation.selected = 0;
                self.dirty = false;
            }
            SessionActionReturn::Start => {
                self.phase = LifecyclePhase::Start;
                self.selected = 0;
                navigation.current_screen = Some(ScreenId::Lifecycle);
                navigation.selected = 0;
                self.dirty = true;
            }
            SessionActionReturn::Load => {
                self.phase = LifecyclePhase::Load;
                self.selected = self.session_action_return_selection;
                navigation.current_screen = Some(ScreenId::Lifecycle);
                navigation.selected = self.selected;
                self.dirty = true;
            }
        }
    }

    fn confirm_session_action(&mut self, navigation: &mut NavigationState) {
        let Some(action) = self.pending_session_action.take() else {
            return;
        };
        self.session_action_return = SessionActionReturn::Load;
        match action {
            PendingSessionAction::NewGame => self.start_new_game(navigation),
            PendingSessionAction::LoadSave(path) => {
                self.selected = self.session_action_return_selection;
                load_save(self, path);
            }
        }
    }

    fn refresh_save_catalog(&mut self) {
        self.save_files = available_save_files();
        self.selected = self.selected.min(save_back_action_index(self));
        self.dirty = true;
    }

    fn refresh_saves(&mut self) {
        self.refresh_save_catalog();
        self.selected = 0;
    }

    pub(crate) fn start_new_game(&mut self, navigation: &mut NavigationState) {
        self.phase = LifecyclePhase::CreateCharacter;
        self.selected = 0;
        self.creation_tab = 0;
        self.appearance_catalogue = crate::content::load_campaign_content().character_parts;
        self.appearance_slots = creation_appearance_slots(self.appearance_catalogue.clone());
        self.appearance_materials = default_appearance_materials(self);
        self.selected_appearance_slot = 0;
        self.selected_appearance_category = 0;
        self.message = None;
        self.quit_save_failed = false;
        self.exit_save_completed = false;
        self.skip_exit_save = false;
        self.pending_exit = false;
        self.pending_death_checkpoint = false;
        self.pending_state = None;
        navigation.return_screen = None;
        navigation.current_screen = Some(ScreenId::Lifecycle);
        navigation.selected = 0;
        self.dirty = true;
    }

    pub(crate) fn start_load_game(&mut self, navigation: &mut NavigationState) -> bool {
        self.start_load_game_with_saves(navigation, available_save_files())
    }

    fn start_load_game_with_saves(
        &mut self,
        navigation: &mut NavigationState,
        save_files: Vec<SaveEntry>,
    ) -> bool {
        self.load_return_to_pause = navigation.current_screen == Some(ScreenId::SpatialExploration);
        self.save_files = save_files;
        self.phase = LifecyclePhase::Load;
        self.selected = 0;
        self.pending_delete_save = None;
        self.message = None;
        navigation.return_screen = None;
        navigation.current_screen = Some(ScreenId::Lifecycle);
        navigation.selected = 0;
        self.dirty = true;
        true
    }

    pub(crate) fn start_quit_confirmation(
        &mut self,
        navigation: &mut NavigationState,
        return_screen: Option<ScreenId>,
    ) {
        self.phase = LifecyclePhase::QuitConfirm;
        self.selected = 1;
        self.message = None;
        self.quit_save_failed = false;
        self.exit_save_completed = false;
        self.skip_exit_save = false;
        self.pending_exit = false;
        self.quit_variant = next_quit_variant();
        navigation.return_screen = return_screen;
        navigation.current_screen = Some(ScreenId::Lifecycle);
        navigation.selected = 1;
        self.dirty = true;
    }

    pub(crate) fn cancel_quit_confirmation(&mut self, navigation: &mut NavigationState) {
        self.quit_save_failed = false;
        self.exit_save_completed = false;
        self.skip_exit_save = false;
        self.pending_exit = false;
        let return_screen = navigation.return_screen.take();
        if matches!(return_screen, Some(ScreenId::SpatialExploration)) && self.session.is_some() {
            self.phase = LifecyclePhase::Complete;
            self.selected = 0;
            self.message = None;
            navigation.current_screen = return_screen;
            navigation.selected = 0;
            self.dirty = false;
        } else {
            self.phase = LifecyclePhase::Start;
            self.selected = 0;
            self.message = None;
            navigation.current_screen = Some(ScreenId::Lifecycle);
            navigation.selected = 0;
            self.dirty = true;
        }
    }

    fn create_character(&mut self) {
        let world_name = self.effective_world_name();
        let character_name = self.effective_character_name();
        let mut state = create_new_state(
            world_name,
            WorldMode::New,
            character_name.clone(),
            String::new(),
        );
        apply_selected_character_appearance(self, &mut state);
        crate::game::world::bootstrap_campaign_content(&mut state);
        let save_path = character_save_path(&GamePaths::get().saves_dir, &character_name);
        self.session = Some(GameSession { state, save_path });
        self.pending_state = None;
        self.phase = LifecyclePhase::Complete;
        self.selected = 0;
        self.message = None;
        self.quit_save_failed = false;
        self.exit_save_completed = false;
        self.skip_exit_save = false;
        self.pending_exit = false;
        self.pending_death_checkpoint = false;
        self.dirty = true;
    }

    fn finish_loading(&mut self) {
        if let Some((mut state, save_path)) = self.pending_state.take() {
            crate::game::world::bootstrap_campaign_content(&mut state);
            if state.character.alive {
                self.session = Some(GameSession { state, save_path });
                self.phase = LifecyclePhase::Complete;
            } else {
                self.session = Some(GameSession { state, save_path });
                self.phase = LifecyclePhase::Death;
            }
            self.selected = 0;
            self.dirty = true;
        }
    }

    fn inherit_character(&mut self) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let name = self.effective_heir_name();
        let state = create_inherited_state(&session.state, name.clone(), String::new());
        let save_path = character_save_path(&GamePaths::get().saves_dir, &name);
        self.session = Some(GameSession { state, save_path });
        self.phase = LifecyclePhase::Complete;
        self.selected = 0;
        self.message = None;
        self.quit_save_failed = false;
        self.exit_save_completed = false;
        self.skip_exit_save = false;
        self.pending_exit = false;
        self.pending_death_checkpoint = false;
        self.dirty = true;
    }
}

#[derive(SystemParam)]
struct LifecycleRenderQueries<'w, 's> {
    roots: Query<'w, 's, Entity, With<BevyScreenRoot>>,
    creation_screens: Query<'w, 's, (), With<LifecycleCreationScreen>>,
    creation_content: Query<'w, 's, Entity, With<LifecycleCreationContent>>,
    load_content: Query<'w, 's, &'static LoadScreenContent>,
    save_rows: Query<'w, 's, (Entity, &'static LoadSaveRow)>,
    empty_states: Query<'w, 's, (), With<LoadEmptyState>>,
    confirmation_dialogs: Query<'w, 's, Entity, With<bevy_presentation::UiConfirmationDialog>>,
    children: Query<'w, 's, &'static Children>,
    tab_buttons: Query<'w, 's, (Entity, &'static bevy_presentation::UiTabButton)>,
    appearance_tab_strips: Query<'w, 's, &'static mut Node, With<LifecycleAppearanceTabStrip>>,
    lifecycle: ResMut<'w, LifecycleState>,
    navigation: ResMut<'w, NavigationState>,
}

fn render_if_dirty(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut portrait_cache: ResMut<bevy_interactions::PortraitImageCache>,
    mut spatial_cache: ResMut<bevy_spatial::SpatialCharacterCompositionCache>,
    spatial_assets: Res<bevy_spatial::SpatialRenderAssets>,
    mut queries: LifecycleRenderQueries,
) {
    if !queries.lifecycle.dirty {
        return;
    }
    // The lifecycle state can change while another dedicated screen (such as
    // Options) is active. In that case, do not rebuild the lifecycle screen or
    // overwrite the destination selected by the input handler. The initial
    // None state is still accepted so Startup can render the start screen.
    if !should_render_lifecycle(queries.navigation.current_screen) {
        return;
    }

    if queries.lifecycle.phase == LifecyclePhase::Load {
        if let Some(hosts) = queries.load_content.iter().next() {
            render_load_content(
                &mut commands,
                *hosts,
                &queries.lifecycle,
                &queries.children,
                &queries.save_rows,
                &queries.empty_states,
                &queries.confirmation_dialogs,
            );
            queries.navigation.current_screen = Some(ScreenId::Lifecycle);
            queries.navigation.selected = queries.lifecycle.selected;
            queries.lifecycle.dirty = false;
            return;
        }
    }

    if queries.lifecycle.phase == LifecyclePhase::CreateCharacter
        && !queries.creation_screens.is_empty()
    {
        if let Some(content) = queries.creation_content.iter().next() {
            bevy_presentation::clear_tab_content(&mut commands, content, &queries.children);
            render_creation_content(
                &mut commands,
                content,
                &queries.lifecycle,
                &mut images,
                &spatial_assets,
                &mut spatial_cache,
                &mut portrait_cache,
            );
            for mut strip in &mut queries.appearance_tab_strips {
                strip.display = if queries.lifecycle.creation_tab == 2 {
                    Display::Flex
                } else {
                    Display::None
                };
            }
            bevy_presentation::update_tab_strip_selections(
                &mut commands,
                &queries.tab_buttons,
                &[
                    queries.lifecycle.creation_tab,
                    queries
                        .lifecycle
                        .selected_appearance_category
                        .saturating_add(4),
                ],
            );
            queries.navigation.current_screen = Some(ScreenId::Lifecycle);
            queries.navigation.selected = queries.lifecycle.selected;
            queries.lifecycle.dirty = false;
            return;
        }
    }

    for root in &queries.roots {
        commands.entity(root).despawn();
    }
    render(
        &mut commands,
        &queries.lifecycle,
        &mut images,
        &spatial_assets,
        &mut spatial_cache,
        &mut portrait_cache,
    );
    queries.navigation.current_screen = Some(ScreenId::Lifecycle);
    queries.navigation.selected = queries.lifecycle.selected;
    queries.lifecycle.dirty = false;
}

fn should_render_lifecycle(current_screen: Option<ScreenId>) -> bool {
    current_screen.is_none() || current_screen == Some(ScreenId::Lifecycle)
}

fn display_version_label() -> String {
    format_display_version(
        env!("CARGO_PKG_VERSION"),
        option_env!("IRONDAHL_VERSION_SUFFIX"),
    )
}

fn format_display_version(package_version: &str, suffix: Option<&str>) -> String {
    let suffix = suffix.map(str::trim).filter(|suffix| !suffix.is_empty());
    match suffix {
        Some(suffix) if suffix.starts_with('-') => format!("v{package_version}{suffix}"),
        Some(suffix) => format!("v{package_version}-{suffix}"),
        None => format!("v{package_version}"),
    }
}

fn render(
    commands: &mut Commands,
    lifecycle: &LifecycleState,
    images: &mut Assets<Image>,
    spatial_assets: &bevy_spatial::SpatialRenderAssets,
    spatial_cache: &mut bevy_spatial::SpatialCharacterCompositionCache,
    portrait_cache: &mut bevy_interactions::PortraitImageCache,
) {
    let root = if lifecycle.phase == LifecyclePhase::Start {
        bevy_presentation::spawn_screen_with_right_detail(commands, "", display_version_label())
    } else {
        bevy_presentation::spawn_screen(commands, "Irondahl")
    };
    let panel = match lifecycle.phase {
        LifecyclePhase::Start => bevy_presentation::spawn_fixed_panel(commands, root),
        LifecyclePhase::CreateCharacter => {
            commands.entity(root).insert(LifecycleCreationScreen);
            let panel = bevy_presentation::spawn_fixed_panel(commands, root);
            commands.entity(panel).insert((
                bevy_presentation::UiSurface,
                BorderColor::all(bevy_presentation::THEME_BORDER),
                BackgroundColor(bevy_presentation::THEME_SURFACE_STRONG),
            ));
            panel
        }
        _ => bevy_presentation::spawn_panel(commands, root),
    };

    match lifecycle.phase {
        LifecyclePhase::Start => render_start(commands, panel, lifecycle),
        LifecyclePhase::Load => render_load(commands, root, panel, lifecycle),
        LifecyclePhase::CreateCharacter => render_creation(
            commands,
            panel,
            lifecycle,
            images,
            spatial_assets,
            spatial_cache,
            portrait_cache,
        ),
        LifecyclePhase::QuitConfirm => render_quit(commands, panel, lifecycle),
        LifecyclePhase::Death => render_death(commands, panel, lifecycle),
        LifecyclePhase::Complete => render_complete(commands, panel, lifecycle),
    }
    if lifecycle.phase != LifecyclePhase::Load {
        render_session_action_confirmation(commands, root, lifecycle);
    }
}

const BEGIN_LIFE_ICON: &str = "new-game";

const START_ACTIONS_WITH_LOAD: &[(&str, &str)] = &[
    ("new-game", "New Game"),
    ("load-game", "Load Game"),
    ("menu", "Developer Tools"),
    ("options", "Options"),
    ("quit", "Quit"),
];

const START_ACTIONS_WITHOUT_LOAD: &[(&str, &str)] = &[
    ("new-game", "New Game"),
    ("menu", "Developer Tools"),
    ("options", "Options"),
    ("quit", "Quit"),
];

fn start_action_visuals(has_load: bool) -> &'static [(&'static str, &'static str)] {
    if has_load {
        START_ACTIONS_WITH_LOAD
    } else {
        START_ACTIONS_WITHOUT_LOAD
    }
}

fn render_start(commands: &mut Commands, panel: Entity, lifecycle: &LifecycleState) {
    bevy_presentation::spawn_muted_label(
        commands,
        panel,
        "The road is quiet. Something is listening.",
    );
    if let Some(message) = &lifecycle.message {
        bevy_presentation::spawn_muted_label(commands, panel, message);
    }
    let actions = start_action_visuals(start_has_load(lifecycle));
    for (index, (icon, label)) in actions.iter().enumerate() {
        let button = bevy_presentation::spawn_action_button_with_min_width(
            commands,
            panel,
            index,
            *icon,
            *label,
            bevy_presentation::UI_START_MENU_ACTION_MIN_WIDTH_PX,
        );
        if lifecycle.selected == index {
            commands
                .entity(button)
                .insert(bevy_presentation::UiSelected);
        }
    }
}

fn load_rows_host_node() -> Node {
    Node {
        width: percent(100),
        min_width: px(0),
        flex_direction: FlexDirection::Column,
        row_gap: bevy_presentation::responsive_vmin(1.389),
        ..default()
    }
}

fn load_auxiliary_host_node() -> Node {
    Node {
        width: percent(100),
        min_width: px(0),
        flex_direction: FlexDirection::Column,
        row_gap: px(4),
        flex_shrink: 0.0,
        ..default()
    }
}

fn update_load_row_button(commands: &mut Commands, button: Entity, index: usize, selected: bool) {
    commands
        .entity(button)
        .insert(bevy_presentation::ChoiceButton { index });
    if selected {
        commands
            .entity(button)
            .insert(bevy_presentation::UiSelected);
    } else {
        commands
            .entity(button)
            .remove::<bevy_presentation::UiSelected>();
    }
}

fn spawn_load_save_row(
    commands: &mut Commands,
    rows_host: Entity,
    index: usize,
    save: &SaveEntry,
    selected: usize,
) -> Entity {
    let row = bevy_presentation::spawn_option_row(commands, rows_host);
    let title = bevy_presentation::spawn_label(commands, row.label, save_title(save));
    let detail = bevy_presentation::spawn_muted_label(commands, row.label, save_detail(save));
    let (load_button, load_label) = bevy_presentation::spawn_compact_action_button_with_text(
        commands,
        row.controls,
        save_load_action_index(index),
        "Load",
    );
    let (export_button, export_label) = bevy_presentation::spawn_compact_action_button_with_text(
        commands,
        row.controls,
        save_export_action_index(index),
        "Export",
    );
    let (delete_button, delete_label) = bevy_presentation::spawn_danger_action_button_with_text(
        commands,
        row.controls,
        save_delete_action_index(index),
        "Delete",
    );
    update_load_row_button(
        commands,
        load_button,
        save_load_action_index(index),
        selected == save_load_action_index(index),
    );
    update_load_row_button(
        commands,
        export_button,
        save_export_action_index(index),
        selected == save_export_action_index(index),
    );
    update_load_row_button(
        commands,
        delete_button,
        save_delete_action_index(index),
        selected == save_delete_action_index(index),
    );
    commands.entity(row.row).insert(LoadSaveRow {
        key: save.path.clone(),
        title,
        detail,
        load_button,
        load_label,
        export_button,
        export_label,
        delete_button,
        delete_label,
    });
    row.row
}

fn reconcile_load_save_rows(
    commands: &mut Commands,
    rows_host: Entity,
    lifecycle: &LifecycleState,
    children: &Query<&Children>,
    existing_rows: &Query<(Entity, &LoadSaveRow)>,
    empty_states: &Query<(), With<LoadEmptyState>>,
) {
    let mut existing = HashMap::new();
    let mut empty_state = None;
    if let Ok(current_children) = children.get(rows_host) {
        for child in current_children.iter() {
            if let Ok((entity, row)) = existing_rows.get(child) {
                existing.insert(row.key.clone(), (entity, row));
            } else if empty_states.get(child).is_ok() {
                empty_state = Some(child);
            }
        }
    }

    let mut ordered = Vec::with_capacity(lifecycle.save_files.len().saturating_add(1));
    for (index, save) in lifecycle.save_files.iter().enumerate() {
        let key = save.path.clone();
        let title = save_title(save);
        let detail = save_detail(save);
        let entity = if let Some((entity, row)) = existing.remove(&key) {
            commands.entity(row.title).insert(Text::new(title));
            commands.entity(row.detail).insert(Text::new(detail));
            commands.entity(row.load_label).insert(Text::new("Load"));
            commands
                .entity(row.export_label)
                .insert(Text::new("Export"));
            commands
                .entity(row.delete_label)
                .insert(Text::new("Delete"));
            update_load_row_button(
                commands,
                row.load_button,
                save_load_action_index(index),
                lifecycle.selected == save_load_action_index(index),
            );
            update_load_row_button(
                commands,
                row.export_button,
                save_export_action_index(index),
                lifecycle.selected == save_export_action_index(index),
            );
            update_load_row_button(
                commands,
                row.delete_button,
                save_delete_action_index(index),
                lifecycle.selected == save_delete_action_index(index),
            );
            entity
        } else {
            spawn_load_save_row(commands, rows_host, index, save, lifecycle.selected)
        };
        ordered.push(entity);
    }

    for (_, (entity, _)) in existing {
        commands.entity(entity).despawn();
    }

    if lifecycle.save_files.is_empty() {
        let entity = empty_state.unwrap_or_else(|| {
            let label =
                bevy_presentation::spawn_muted_label(commands, rows_host, "No saves found.");
            commands.entity(label).insert(LoadEmptyState);
            label
        });
        commands.entity(entity).insert(Text::new("No saves found."));
        ordered.push(entity);
    } else if let Some(entity) = empty_state {
        commands.entity(entity).despawn();
    }
    commands.entity(rows_host).replace_children(&ordered);
}

fn render_load_footer(commands: &mut Commands, footer: Entity, lifecycle: &LifecycleState) {
    let import_index = save_import_action_index(lifecycle);
    let import = bevy_presentation::spawn_compact_action_button(
        commands,
        footer,
        import_index,
        "Import save",
    );
    update_load_row_button(
        commands,
        import,
        import_index,
        lifecycle.selected == import_index,
    );

    let back_index = save_back_action_index(lifecycle);
    let back = bevy_presentation::spawn_compact_action_button(commands, footer, back_index, "Back");
    update_load_row_button(commands, back, back_index, lifecycle.selected == back_index);
}

fn render_load_message(commands: &mut Commands, messages: Entity, lifecycle: &LifecycleState) {
    if let Some(message) = &lifecycle.message {
        bevy_presentation::spawn_context_message(commands, messages, message);
    }
}

fn render_session_action_confirmation(
    commands: &mut Commands,
    root: Entity,
    lifecycle: &LifecycleState,
) {
    let Some(action) = lifecycle.pending_session_action.as_ref() else {
        return;
    };
    let (title, message, confirm_label) = match action {
        PendingSessionAction::NewGame => (
            "BEGIN A NEW GAME?",
            concat!(
                "Your current life stays at its last saved checkpoint. Any progress since then ",
                "will be lost; if it has no checkpoint, it cannot be restored."
            )
            .to_string(),
            "Begin new game",
        ),
        PendingSessionAction::LoadSave(path) => {
            let save_name = lifecycle
                .save_files
                .iter()
                .find(|save| &save.path == path)
                .map(save_title)
                .unwrap_or_else(|| {
                    path.file_name()
                        .map(|name| name.to_string_lossy().to_string())
                        .unwrap_or_else(|| path.display().to_string())
                });
            (
                "LOAD THIS SAVE?",
                format!(
                    "Load {save_name}? {}",
                    concat!(
                        "Your current life stays at its last saved checkpoint. Any progress since then ",
                        "will be lost; if it has no checkpoint, it cannot be restored."
                    )
                ),
                "Load save",
            )
        }
    };
    let (confirm_index, cancel_index) = session_action_dialog_indices(lifecycle);
    bevy_presentation::spawn_confirmation_dialog(
        commands,
        root,
        bevy_presentation::ConfirmationDialogSpec {
            title,
            message: &message,
            confirm_index,
            cancel_index,
            confirm_label,
            cancel_label: "Cancel",
        },
    );
}

fn render_load_confirmation(commands: &mut Commands, root: Entity, lifecycle: &LifecycleState) {
    let Some(path) = lifecycle.pending_delete_save.as_ref() else {
        return;
    };
    let title = lifecycle
        .save_files
        .iter()
        .find(|save| &save.path == path)
        .map(save_title)
        .unwrap_or_else(|| {
            path.file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| path.display().to_string())
        });
    let (confirm, cancel) = delete_dialog_action_indices(lifecycle);
    bevy_presentation::spawn_confirmation_dialog(
        commands,
        root,
        bevy_presentation::ConfirmationDialogSpec {
            title: "DELETE SAVE?",
            message: &format!("Permanently delete {title}? This cannot be undone."),
            confirm_index: confirm,
            cancel_index: cancel,
            confirm_label: "Delete permanently",
            cancel_label: "Cancel",
        },
    );
}

fn render_load_content(
    commands: &mut Commands,
    hosts: LoadScreenContent,
    lifecycle: &LifecycleState,
    children: &Query<&Children>,
    save_rows: &Query<(Entity, &LoadSaveRow)>,
    empty_states: &Query<(), With<LoadEmptyState>>,
    confirmation_dialogs: &Query<Entity, With<bevy_presentation::UiConfirmationDialog>>,
) {
    reconcile_load_save_rows(
        commands,
        hosts.rows,
        lifecycle,
        children,
        save_rows,
        empty_states,
    );
    bevy_presentation::clear_content_host(commands, hosts.messages, children);
    bevy_presentation::clear_content_host(commands, hosts.footer, children);
    render_load_message(commands, hosts.messages, lifecycle);
    render_load_footer(commands, hosts.footer, lifecycle);

    let existing_dialogs = children
        .get(hosts.root)
        .map(|root_children| {
            root_children
                .iter()
                .filter(|entity| confirmation_dialogs.get(*entity).is_ok())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if lifecycle.pending_delete_save.is_some() || lifecycle.pending_session_action.is_some() {
        if existing_dialogs.is_empty() {
            if lifecycle.pending_delete_save.is_some() {
                render_load_confirmation(commands, hosts.root, lifecycle);
            } else {
                render_session_action_confirmation(commands, hosts.root, lifecycle);
            }
        }
    } else {
        for dialog in existing_dialogs {
            commands.entity(dialog).despawn();
        }
    }
}

fn render_load(commands: &mut Commands, root: Entity, panel: Entity, lifecycle: &LifecycleState) {
    let list = bevy_presentation::spawn_scrollable_list(commands, panel);
    bevy_presentation::spawn_label(commands, list, "SAVES");
    bevy_presentation::spawn_gothic_divider(
        commands,
        list,
        bevy_presentation::GothicDividerStyle::Plain,
    );
    bevy_presentation::spawn_muted_label(
        commands,
        list,
        "Choose a life to continue. Imports never overwrite existing saves.",
    );

    let rows = commands.spawn(load_rows_host_node()).id();
    commands.entity(list).add_child(rows);
    let messages = commands.spawn(load_auxiliary_host_node()).id();
    commands.entity(panel).add_child(messages);
    let footer = bevy_presentation::spawn_option_footer(commands, panel);
    commands.entity(root).insert(LoadScreenContent {
        root,
        rows,
        messages,
        footer,
    });

    if lifecycle.save_files.is_empty() {
        let empty = bevy_presentation::spawn_muted_label(commands, rows, "No saves found.");
        commands.entity(empty).insert(LoadEmptyState);
    } else {
        for (index, save) in lifecycle.save_files.iter().enumerate() {
            spawn_load_save_row(commands, rows, index, save, lifecycle.selected);
        }
    }
    render_load_message(commands, messages, lifecycle);
    render_load_footer(commands, footer, lifecycle);
    if lifecycle.pending_delete_save.is_some() {
        render_load_confirmation(commands, root, lifecycle);
    } else {
        render_session_action_confirmation(commands, root, lifecycle);
    }
}

fn render_creation(
    commands: &mut Commands,
    panel: Entity,
    lifecycle: &LifecycleState,
    images: &mut Assets<Image>,
    spatial_assets: &bevy_spatial::SpatialRenderAssets,
    spatial_cache: &mut bevy_spatial::SpatialCharacterCompositionCache,
    portrait_cache: &mut bevy_interactions::PortraitImageCache,
) {
    bevy_presentation::spawn_tab_strip(
        commands,
        panel,
        &["World", "Identity", "Appearance", "Review"],
        lifecycle.creation_tab,
    );
    // Keep the category strip in the fixed navigation stack, but collapse it
    // entirely unless the general Appearance section is active.
    let categories = creation_appearance_categories(lifecycle);
    let category_labels = categories.iter().map(String::as_str).collect::<Vec<_>>();
    let category_strip = bevy_presentation::spawn_tab_strip_with_offset_display(
        commands,
        panel,
        &category_labels,
        lifecycle
            .selected_appearance_category
            .min(categories.len().saturating_sub(1)),
        4,
        if lifecycle.creation_tab == 2 {
            Display::Flex
        } else {
            Display::None
        },
    );
    commands
        .entity(category_strip)
        .insert(LifecycleAppearanceTabStrip);
    let tab_content = bevy_presentation::spawn_tab_content(commands, panel);
    commands
        .entity(tab_content)
        .insert(LifecycleCreationContent);
    render_creation_content(
        commands,
        tab_content,
        lifecycle,
        images,
        spatial_assets,
        spatial_cache,
        portrait_cache,
    );
}

fn render_creation_content(
    commands: &mut Commands,
    tab_content: Entity,
    lifecycle: &LifecycleState,
    images: &mut Assets<Image>,
    spatial_assets: &bevy_spatial::SpatialRenderAssets,
    spatial_cache: &mut bevy_spatial::SpatialCharacterCompositionCache,
    portrait_cache: &mut bevy_interactions::PortraitImageCache,
) {
    let show_previews = matches!(lifecycle.creation_tab, 2 | 3);
    let workspace = bevy_presentation::spawn_workspace_with_primary_visibility(
        commands,
        tab_content,
        show_previews,
    );
    if show_previews {
        let previews = bevy_presentation::spawn_character_preview_pair(commands, workspace.primary);
        render_creation_previews(
            commands,
            previews,
            lifecycle,
            images,
            spatial_assets,
            spatial_cache,
            portrait_cache,
        );
    }
    let controls = workspace.inspector;

    match lifecycle.creation_tab {
        0 => {
            bevy_presentation::spawn_muted_label(
                commands,
                controls,
                "Name the world in which this story will unfold.",
            );
            bevy_presentation::spawn_text_input_field(
                commands,
                controls,
                0,
                "World name",
                &lifecycle.world_name,
                lifecycle.selected == 0,
            );
        }
        1 => {
            bevy_presentation::spawn_muted_label(
                commands,
                controls,
                "Choose the name by which your character will be known.",
            );
            bevy_presentation::spawn_text_input_field(
                commands,
                controls,
                1,
                "First name",
                &lifecycle.character_first_name,
                lifecycle.selected == 1,
            );
            bevy_presentation::spawn_text_input_field(
                commands,
                controls,
                2,
                "Last name",
                &lifecycle.character_last_name,
                lifecycle.selected == 2,
            );
        }
        2 => render_creation_appearance_controls(commands, controls, lifecycle),
        3 => {
            bevy_presentation::spawn_label(commands, controls, "WORLD");
            bevy_presentation::spawn_muted_label(
                commands,
                controls,
                lifecycle.effective_world_name(),
            );
            bevy_presentation::spawn_label(commands, controls, "CHARACTER");
            bevy_presentation::spawn_muted_label(
                commands,
                controls,
                lifecycle.effective_character_name(),
            );
            bevy_presentation::spawn_label(commands, controls, "APPEARANCE");
            let categories = creation_appearance_categories(lifecycle);
            for category in categories
                .iter()
                .filter(|category| category.as_str() != "COLORS")
            {
                let choices = lifecycle
                    .appearance_slots
                    .iter()
                    .filter(|slot| creation_appearance_category(slot) == category.as_str())
                    .map(|slot| {
                        format!(
                            "{}: {}",
                            creation_appearance_slot_label(slot),
                            creation_appearance_choice_label(slot)
                        )
                    })
                    .collect::<Vec<_>>();
                if !choices.is_empty() {
                    bevy_presentation::spawn_muted_label(
                        commands,
                        controls,
                        format!("{category}: {}", choices.join(" · ")),
                    );
                }
            }
            let materials = creation_material_names(lifecycle);
            if !materials.is_empty() {
                let palette_summary = materials
                    .iter()
                    .map(|material| {
                        let colour = lifecycle
                            .appearance_materials
                            .get(material)
                            .copied()
                            .unwrap_or_else(|| {
                                crate::character_appearance::default_material_colour(material)
                            });
                        format!(
                            "{}: {}",
                            humanize_appearance_token(material),
                            material_colour_label(material, colour)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" · ");
                bevy_presentation::spawn_muted_label(
                    commands,
                    controls,
                    format!("Colors: {palette_summary}"),
                );
            }
            if lifecycle.appearance_slots.is_empty() {
                bevy_presentation::spawn_muted_label(
                    commands,
                    controls,
                    "No player-selectable appearance parts are available.",
                );
            }

            let footer = bevy_presentation::spawn_option_footer(commands, tab_content);
            let cancel =
                bevy_presentation::spawn_action_button(commands, footer, 8, "back", "Cancel");
            if lifecycle.selected == 8 {
                commands
                    .entity(cancel)
                    .insert(bevy_presentation::UiSelected);
            }
            let begin = bevy_presentation::spawn_action_button(
                commands,
                footer,
                7,
                BEGIN_LIFE_ICON,
                "Begin Life",
            );
            if lifecycle.selected == 7 {
                commands.entity(begin).insert(bevy_presentation::UiSelected);
            }
        }
        _ => {}
    }
}

fn render_creation_previews(
    commands: &mut Commands,
    previews: bevy_presentation::CharacterPreviewRegions,
    lifecycle: &LifecycleState,
    images: &mut Assets<Image>,
    spatial_assets: &bevy_spatial::SpatialRenderAssets,
    spatial_cache: &mut bevy_spatial::SpatialCharacterCompositionCache,
    portrait_cache: &mut bevy_interactions::PortraitImageCache,
) {
    let selected_ids = selected_appearance_part_ids(lifecycle);
    // Keep fixed structural parts (notably the non-selectable Narrow head)
    // available to both portrait and spatial composition. Selectors are only a
    // view over this full campaign catalogue, not the catalogue itself.
    let selected_parts = lifecycle.appearance_catalogue.clone();

    let portrait = CharacterPortraitView {
        layers: crate::character_appearance::resolve_character_portrait(
            &selected_parts,
            &selected_ids,
        )
        .into_iter()
        .map(|layer| CharacterPortraitLayerView {
            id: layer.id,
            slot: layer.slot,
            asset: layer.asset,
            layer: layer.layer,
            material_masks: layer.material_masks,
        })
        .collect(),
        material_colors: lifecycle.appearance_materials.clone(),
    };
    bevy_interactions::populate_portrait_canvas(
        commands,
        previews.portrait_canvas,
        previews.portrait_region,
        &portrait,
        Some("Detailed character artwork is unavailable."),
        images,
        portrait_cache,
    );
    bevy_presentation::spawn_muted_label(
        commands,
        previews.portrait_region,
        lifecycle.effective_character_name(),
    );

    match bevy_spatial::compose_character_creation_preview(
        &selected_parts,
        &selected_ids,
        &lifecycle.appearance_materials,
        images,
        spatial_assets,
        spatial_cache,
    ) {
        Some(image) => {
            let sprite = commands
                .spawn((
                    ImageNode::new(image),
                    Node {
                        width: percent(100),
                        height: percent(100),
                        ..default()
                    },
                ))
                .id();
            commands.entity(previews.spatial_canvas).add_child(sprite);
        }
        None => {
            bevy_presentation::spawn_muted_label(
                commands,
                previews.spatial_region,
                "Spatial character artwork is unavailable.",
            );
        }
    }
}

fn render_creation_appearance_controls(
    commands: &mut Commands,
    controls: Entity,
    lifecycle: &LifecycleState,
) {
    let categories = creation_appearance_categories(lifecycle);
    let selected_category = categories
        .get(lifecycle.selected_appearance_category)
        .map(String::as_str)
        .unwrap_or("APPEARANCE");
    bevy_presentation::spawn_label(commands, controls, selected_category);

    if selected_category == "COLORS" {
        let materials = creation_material_names(lifecycle);
        let material_offset = lifecycle.appearance_slots.len().saturating_mul(2);
        for (index, material) in materials.iter().enumerate() {
            let colour = lifecycle
                .appearance_materials
                .get(material)
                .copied()
                .unwrap_or_else(|| crate::character_appearance::default_material_colour(material));
            let previous_index = 3 + material_offset + index * 2;
            bevy_presentation::spawn_stacked_option_selector(
                commands,
                controls,
                humanize_appearance_token(material),
                material_colour_label(material, colour),
                previous_index,
                previous_index + 1,
                lifecycle.selected,
            );
        }
        if materials.is_empty() {
            bevy_presentation::spawn_muted_label(
                commands,
                controls,
                "No recolourable materials are available for the selected appearance.",
            );
        }
    } else {
        let mut visible_choices = 0usize;
        for (index, slot) in lifecycle.appearance_slots.iter().enumerate() {
            if creation_appearance_category(slot) != selected_category {
                continue;
            }
            let choice_count = crate::character_appearance::player_appearance_choice_count(
                &slot.name,
                slot.selection,
                slot.parts.len(),
            );
            if choice_count == 0 {
                continue;
            }
            visible_choices += 1;
            let previous_index = 3 + index * 2;
            bevy_presentation::spawn_stacked_option_selector(
                commands,
                controls,
                creation_appearance_slot_label(slot),
                creation_appearance_choice_label(slot),
                previous_index,
                previous_index + 1,
                lifecycle.selected,
            );
        }
        if visible_choices == 0 {
            bevy_presentation::spawn_muted_label(
                commands,
                controls,
                "No editable appearance choices are available in this category.",
            );
        }
    }
}

fn visible_creation_selection_indices(lifecycle: &LifecycleState) -> Vec<usize> {
    let categories = creation_appearance_categories(lifecycle);
    let Some(category) = categories.get(lifecycle.selected_appearance_category) else {
        return Vec::new();
    };
    let mut indices = Vec::new();
    if category.as_str() == "COLORS" {
        let material_offset = lifecycle.appearance_slots.len().saturating_mul(2);
        for material_index in 0..creation_material_names(lifecycle).len() {
            let previous_index = 3 + material_offset + material_index * 2;
            indices.push(previous_index);
            indices.push(previous_index + 1);
        }
    } else {
        for (slot_index, slot) in lifecycle.appearance_slots.iter().enumerate() {
            if creation_appearance_category(slot) != category.as_str() {
                continue;
            }
            let choice_count = crate::character_appearance::player_appearance_choice_count(
                &slot.name,
                slot.selection,
                slot.parts.len(),
            );
            if choice_count == 0 {
                continue;
            }
            let previous_index = 3 + slot_index * 2;
            indices.push(previous_index);
            indices.push(previous_index + 1);
        }
    }
    indices
}

fn creation_appearance_categories(lifecycle: &LifecycleState) -> Vec<String> {
    const CATEGORY_ORDER: [&str; 4] = ["HEAD & FACE", "CLOTHING", "BODY", "ANATOMY"];

    let mut categories = Vec::new();
    for preferred in CATEGORY_ORDER {
        if lifecycle
            .appearance_slots
            .iter()
            .any(|slot| creation_appearance_category(slot) == preferred)
        {
            categories.push(preferred.to_string());
        }
    }
    // Preserve extensibility for mod-defined appearance slots without letting
    // their names reorder the standard player-facing categories.
    for slot in &lifecycle.appearance_slots {
        let category = creation_appearance_category(slot);
        if !categories.contains(&category) {
            categories.push(category);
        }
    }
    if !creation_material_names(lifecycle).is_empty() {
        categories.push("COLORS".to_string());
    }
    if categories.is_empty() {
        categories.push("APPEARANCE".to_string());
    }
    categories
}

fn select_creation_appearance_category(
    lifecycle: &mut LifecycleState,
    navigation: &mut NavigationState,
    category: usize,
) {
    let categories = creation_appearance_categories(lifecycle);
    if category >= categories.len() {
        return;
    }
    lifecycle.creation_tab = 2;
    lifecycle.selected_appearance_category = category;
    if categories[category].as_str() != "COLORS" {
        if let Some(slot_index) = lifecycle
            .appearance_slots
            .iter()
            .position(|slot| creation_appearance_category(slot) == categories[category])
        {
            lifecycle.selected_appearance_slot = slot_index;
        }
    }
    lifecycle.selected = visible_creation_selection_indices(lifecycle)
        .first()
        .copied()
        .unwrap_or(3);
    navigation.selected = lifecycle.selected;
    lifecycle.dirty = true;
}

fn creation_appearance_category(slot: &CreationAppearanceSlot) -> String {
    if slot.selection == crate::content::CharacterPartSelection::SpatialAppearance {
        return "ANATOMY".to_string();
    }
    match slot.name.to_ascii_lowercase().as_str() {
        "hair" | "face" | "head_shape" | "eyes" | "eyebrows" | "mouth" | "facial_hair"
        | "scars" | "age" => "HEAD & FACE".to_string(),
        "body" | "headgear" | "accessory" => "CLOTHING".to_string(),
        "arms" | "legs" => "BODY".to_string(),
        _ => humanize_appearance_token(&slot.name).to_ascii_uppercase(),
    }
}

fn creation_appearance_slot_label(slot: &CreationAppearanceSlot) -> String {
    let name = match slot.name.as_str() {
        "body" => "Clothing".to_string(),
        "headgear" => "Headgear".to_string(),
        "accessory" => "Accessories".to_string(),
        "head_shape" => "Head shape".to_string(),
        "eyes" => "Eyes".to_string(),
        "eyebrows" => "Eyebrows".to_string(),
        "mouth" => "Mouth".to_string(),
        "facial_hair" => "Facial hair".to_string(),
        "scars" => "Scars".to_string(),
        "age" => "Age details".to_string(),
        _ => humanize_appearance_token(&slot.name),
    };
    if slot.selection == crate::content::CharacterPartSelection::SpatialAppearance {
        format!("{name} (spatial)")
    } else {
        name
    }
}

fn creation_appearance_choice_label(slot: &CreationAppearanceSlot) -> String {
    if slot.selection == crate::content::CharacterPartSelection::Appearance
        && slot.selected_part == slot.parts.len()
        && crate::character_appearance::appearance_slot_has_none_choice(&slot.name)
    {
        return "None".to_string();
    }
    slot.parts
        .get(slot.selected_part)
        .map(|part| match part.id.as_str() {
            "portrait.head_shape.narrow" => "Narrow".to_string(),
            "portrait.head_shape.balanced" => "Balanced".to_string(),
            "portrait.head_shape.broad" => "Broad".to_string(),
            "portrait.eyes.almond" => "Almond".to_string(),
            "portrait.eyes.deep_set" => "Deep-set".to_string(),
            "portrait.eyes.narrow" => "Narrow".to_string(),
            "portrait.eyebrows.natural" => "Natural".to_string(),
            "portrait.eyebrows.straight" => "Straight".to_string(),
            "portrait.eyebrows.heavy" => "Heavy".to_string(),
            "portrait.mouth.neutral" => "Neutral".to_string(),
            "portrait.mouth.firm" => "Firm".to_string(),
            "portrait.mouth.slight_smile" => "Slight smile".to_string(),
            "portrait.facial_hair.moustache" => "Moustache".to_string(),
            "portrait.facial_hair.stubble" => "Stubble".to_string(),
            "portrait.facial_hair.short_beard" => "Short beard".to_string(),
            "portrait.facial_hair.full_beard" => "Full beard".to_string(),
            "portrait.facial_hair.goatee" => "Goatee".to_string(),
            "portrait.scars.cheek" => "Cheek scar".to_string(),
            "portrait.scars.brow" => "Brow scar".to_string(),
            "portrait.scars.lip" => "Lip scar".to_string(),
            "portrait.age.mature" => "Mature".to_string(),
            "portrait.age.weathered" => "Weathered".to_string(),
            "portrait.hair.charcoal_short" => "Short hair".to_string(),
            "portrait.hair.silver_long" => "Long hair".to_string(),
            "portrait.hair.russet_cropped" => "Cropped hair".to_string(),
            "portrait.body.warden" => "Warden garb".to_string(),
            "portrait.body.traveler" => "Traveler garb".to_string(),
            "portrait.body.shroud" => "Shroud".to_string(),
            "portrait.accessory.fur_collar" => "Fur collar".to_string(),
            _ => humanize_appearance_token(&part.id),
        })
        .unwrap_or_else(|| "Unavailable".to_string())
}

fn humanize_appearance_token(value: &str) -> String {
    let token = value.rsplit(['.', ':', '/', '\\']).next().unwrap_or(value);
    token
        .split(['_', '-'])
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut characters = word.chars();
            characters
                .next()
                .map(|first| first.to_uppercase().collect::<String>() + characters.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Debug, Clone, Copy)]
struct QuitVariant {
    question: &'static str,
    leave: &'static str,
    stay: &'static str,
    art: &'static str,
}

const QUIT_VARIANTS: [QuitVariant; 16] = [
    QuitVariant {
        question: "You can still hear your name after the room goes quiet.",
        leave: "Let it call.",
        stay: "Answer it.",
        art: r#"             .-.
            /   \
           |  () |
           |  /  |
            \\___/
              )
            (  (
             \\__)
"#,
    },
    QuitVariant {
        question: "The fire is dying. There are still pages left unread.",
        leave: "Close the book.",
        stay: "Turn the page.",
        art: r#"          /\
         /  \
        / /\ \
       / /  \ \
      /_/____\_\
        ||  ||
        ||  ||
        ||  ||
       _||__||_
"#,
    },
    QuitVariant {
        question: "Night has swallowed the road. Your footprints will not outlast it.",
        leave: "Let them fade.",
        stay: "Leave one more behind.",
        art: r#"       _..._       _..._
     .-'     '-. .-'     '-'.
    /           V           \
   /      _           _      \
   |     (_)         (_)     |
   |          .---.          |
    \        /     \        /
     '-._____'-----'_____.-'
"#,
    },
    QuitVariant {
        question: "The last ember is black. Beside it, the stone keeps its silence.",
        leave: "Let the silence stand.",
        stay: "Break the silence.",
        art: r#"            .
           / \
          /   \
         /_____\
         |     |
         | RIP |
         |     |
         |_____|
"#,
    },
    QuitVariant {
        question: "The gate is shut. Nothing beyond it is asking you to return.",
        leave: "Let it stay shut.",
        stay: "Open it once more.",
        art: r#"        ______________________
       /|                    |\
      / |                    | \
     /  |                    |  \
    /   |                    |   \
   /    |                    |    \
  /_____|____________________|_____\
        |                    |
        |        ____        |
        |       |    |       |
        |       |    |       |
        |_______|____|_______|
"#,
    },
    QuitVariant {
        question: "The flame is gone. You remember how the warmth felt.",
        leave: "Let the memory cool.",
        stay: "Strike one more spark.",
        art: r#"             /\
            /  \
           /____\
          |      |
          |  __  |
          | |  | |
          | |__| |
          |______|
             ||
          ___||___
         |        |
         |  .  .  |
         |________|
"#,
    },
    QuitVariant {
        question: "The road goes on without you. It always knew how.",
        leave: "Let it go without me.",
        stay: "Not without me.",
        art: r#"             /\                 /\
            /  \               /  \
           /    \             /    \
          /      \___________/      \
         /                         \
        /                           \
       /_____________________________\
                    ||
                    ||
                    ||
                    ||
"#,
    },
    QuitVariant {
        question: "The dead have patience. The living are the ones who run out.",
        leave: "Let the dead wait.",
        stay: "I am not finished.",
        art: r#"       _        _        _
      | |      | |      | |
     _| |__   _| |__   _| |__
    /     \  /     \  /     \
   /       \/       \/       \
        |     |     |
        |     |     |
   _____|_____|_____|_____
"#,
    },
    QuitVariant {
        question: "You were certain there was only one heartbeat.",
        leave: "Let the other one fade.",
        stay: "Listen again.",
        art: r#"      _    _      _    _
     / \\__/ \\____/ \\__/ \\         \\/       \\/
          \\______
"#,
    },
    QuitVariant {
        question: "There is still heat in the ashes, but it remembers no one.",
        leave: "Let it forget me.",
        stay: "Give it one more ember.",
        art: r#"             .-.
            (   )
             \ /
              V
          _.-'''-._
        .'         '.
       /   .     .   \
      |    |     |    |
       \   '.___.'   /
        '._       _.'
           '-----'
"#,
    },
    QuitVariant {
        question: "The mirror will not show you leaving.",
        leave: "Leave it behind.",
        stay: "Look again.",
        art: r#"       .-----------.
      /             \\
     |      /\\      |
     |     /  \\     |
     |    /____\\    |
     |               |
      \\             /
       '-----------'
"#,
    },
    QuitVariant {
        question: "The names on the stones are wearing thin.",
        leave: "Let them disappear.",
        stay: "Remember them a little longer.",
        art: r#"       __________   __________   __________
      |          | |          | |          |
      |  ....... | |  ....... | |  ....... |
      |  .....  | |  .....  | |  .....  |
      |__________| |__________| |__________|
"#,
    },
    QuitVariant {
        question: "The night took what it came for. One ember is still breathing.",
        leave: "Let it go quiet.",
        stay: "Keep it alive.",
        art: r#"          .-.
         (   )
          \ /
           |
        ___|___
       /       \
      /         \
     |  .----.  |
     | |      | |
      \ \____/ /
       '------'
"#,
    },
    QuitVariant {
        question: "You hear breathing. It stops when you do.",
        leave: "Keep walking.",
        stay: "Hold your breath.",
        art: r#"        .-""""-.
      .'  .--.  '.
     /   (    )   \\
     |    \\__/    |
      \\          /
       '---..---'
"#,
    },
    QuitVariant {
        question: "The rain washed the blood from the stones. Not the memory.",
        leave: "Let the rain finish the work.",
        stay: "Remember why it was spilled.",
        art: r#"          _________
         /________/|
        |        | |
        |   /\   | |
        |  /  \  | |
        | /____\ | /
        |________|/
           .  .
        .  .  .  .
"#,
    },
    QuitVariant {
        question: "You have been alone for a long time. Something disagrees.",
        leave: "Let it be wrong.",
        stay: "Let it speak.",
        art: r#"        .----.     .----.
       /      \\   /      \\
      |        | |        |
      |        | |        |
       \\______/   \\______/
"#,
    },
];

fn next_quit_variant() -> usize {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.subsec_nanos() as usize)
        .unwrap_or(0);
    nanos % QUIT_VARIANTS.len()
}

fn quit_confirmation_visuals(
    variant: &QuitVariant,
    save_failed: bool,
) -> [(&'static str, &'static str); 2] {
    [
        (
            "quit",
            if save_failed {
                "Quit without saving"
            } else {
                variant.leave
            },
        ),
        ("resume", variant.stay),
    ]
}

fn render_quit(commands: &mut Commands, panel: Entity, lifecycle: &LifecycleState) {
    let variant = QUIT_VARIANTS
        .get(lifecycle.quit_variant % QUIT_VARIANTS.len())
        .expect("quit variant should exist");
    bevy_presentation::spawn_muted_label(commands, panel, variant.question);
    if lifecycle.quit_save_failed {
        if let Some(message) = &lifecycle.message {
            bevy_presentation::spawn_muted_label(commands, panel, message);
        }
    } else if lifecycle.session.is_some() {
        bevy_presentation::spawn_muted_label(
            commands,
            panel,
            "Your current life will be saved before you leave.",
        );
    }
    let art = commands
        .spawn((
            Text::new(variant.art),
            Node {
                width: percent(100),
                min_width: px(0),
                max_width: percent(100),
                flex_shrink: 1.0,
                ..default()
            },
            TextLayout::new(Justify::Center, LineBreak::NoWrap),
            bevy_presentation::TextContent,
            TextFont::from_font_size(bevy_presentation::muted_font_size()),
            TextColor(bevy_presentation::THEME_TEXT),
        ))
        .id();
    commands.entity(panel).add_child(art);
    bevy_presentation::spawn_gothic_divider(
        commands,
        panel,
        bevy_presentation::GothicDividerStyle::Plain,
    );
    for (index, (icon, label)) in quit_confirmation_visuals(variant, lifecycle.quit_save_failed)
        .into_iter()
        .enumerate()
    {
        let button = bevy_presentation::spawn_action_button(commands, panel, index, icon, label);
        if lifecycle.selected == index {
            commands
                .entity(button)
                .insert(bevy_presentation::UiSelected);
        }
    }
}

fn complete_action_visuals(
    has_pending_load: bool,
    save_failed: bool,
) -> (&'static str, &'static str) {
    if has_pending_load {
        ("explore", "Continue")
    } else if save_failed {
        ("quit", "Quit without saving")
    } else {
        ("quit", "Quit")
    }
}

fn render_complete(commands: &mut Commands, panel: Entity, lifecycle: &LifecycleState) {
    let Some(session) = lifecycle.session.as_ref() else {
        bevy_presentation::spawn_muted_label(commands, panel, "No active life.");
        let button = bevy_presentation::spawn_action_button(commands, panel, 0, "quit", "Quit");
        if lifecycle.selected == 0 {
            commands
                .entity(button)
                .insert(bevy_presentation::UiSelected);
        }
        return;
    };
    bevy_presentation::spawn_label(
        commands,
        panel,
        format!("{} is ready.", session.state.character.display_name()),
    );
    let has_pending_load = lifecycle.pending_state.is_some();
    bevy_presentation::spawn_muted_label(
        commands,
        panel,
        if has_pending_load {
            "Confirm to load this save and continue into spatial exploration."
        } else {
            "The active life is ready to continue in spatial exploration."
        },
    );
    if let Some(message) = &lifecycle.message {
        bevy_presentation::spawn_muted_label(commands, panel, message);
    }
    bevy_presentation::spawn_gothic_divider(
        commands,
        panel,
        bevy_presentation::GothicDividerStyle::Plain,
    );
    let (icon, label) = complete_action_visuals(has_pending_load, lifecycle.quit_save_failed);
    let button = bevy_presentation::spawn_action_button(commands, panel, 0, icon, label);
    if lifecycle.selected == 0 {
        commands
            .entity(button)
            .insert(bevy_presentation::UiSelected);
    }
}

fn death_action_visuals(save_failed: bool) -> [(&'static str, &'static str); 3] {
    [
        ("new-game", "Create a new world"),
        ("character", "Inherit this world with a new character"),
        (
            "quit",
            if save_failed {
                "Quit without saving"
            } else {
                "Quit"
            },
        ),
    ]
}

fn render_death(commands: &mut Commands, panel: Entity, lifecycle: &LifecycleState) {
    let Some(session) = lifecycle.session.as_ref() else {
        return;
    };
    let view = build_death_view(&session.state);
    bevy_presentation::spawn_label(commands, panel, view.screen.title);
    if let Some(subtitle) = view.screen.subtitle {
        bevy_presentation::spawn_muted_label(commands, panel, subtitle);
    }
    for line in view.screen.body {
        bevy_presentation::spawn_label(commands, panel, line);
    }
    bevy_presentation::spawn_muted_label(commands, panel, view.memory_note);
    if let Some(message) = &lifecycle.message {
        bevy_presentation::spawn_muted_label(commands, panel, message);
    }
    bevy_presentation::spawn_gothic_divider(
        commands,
        panel,
        bevy_presentation::GothicDividerStyle::Ornate,
    );
    for (index, (icon, label)) in death_action_visuals(lifecycle.quit_save_failed)
        .into_iter()
        .enumerate()
    {
        let button = bevy_presentation::spawn_action_button(commands, panel, index, icon, label);
        if lifecycle.selected == index {
            commands
                .entity(button)
                .insert(bevy_presentation::UiSelected);
        }
    }
}

fn build_death_view(state: &GameState) -> DeathView {
    let character = crate::presentation::CharacterView {
        name: state.character.name.clone(),
        title: state.character.title.clone(),
        hp: state.character.hp,
        max_hp: state.character.max_hp,
    };
    let location_name = state
        .world
        .location_by_id(state.character.location_id)
        .map(|location| location.name.clone())
        .unwrap_or_else(|| "an unknown place".to_string());
    let deeds = state
        .world
        .history
        .iter()
        .filter(|entry| {
            entry.text.contains(&character.display_name()) && entry.text.contains("completed ")
        })
        .map(|entry| entry.text.clone())
        .take(5)
        .collect::<Vec<_>>();
    let faction_standing = state
        .factions
        .iter()
        .map(|faction| FactionView {
            name: faction.name.clone(),
            reputation: faction.reputation,
            memories: Vec::new(),
        })
        .collect::<Vec<_>>();
    let dropped_items = state
        .corpses
        .last()
        .map(|corpse| {
            corpse
                .inventory
                .iter()
                .map(|item| ItemView {
                    id: item.id,
                    name: item.name.clone(),
                    description: item.description.clone(),
                    equipped: corpse
                        .equipped_items
                        .iter()
                        .any(|equipped| equipped.item_id == item.id),
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let mut body = vec![format!(
        "{} died at {} on turn {}.",
        character.display_name(),
        location_name,
        state.character.turn
    )];
    body.push(String::new());
    body.push("Deeds remembered:".to_string());
    if deeds.is_empty() {
        body.push("  None recorded.".to_string());
    } else {
        body.extend(deeds.iter().map(|deed| format!("  - {deed}")));
    }
    body.push(String::new());
    body.push("Faction standing at death:".to_string());
    if faction_standing.is_empty() {
        body.push("  None recorded.".to_string());
    } else {
        body.extend(
            faction_standing
                .iter()
                .map(|faction| format!("  - {} {:+}", faction.name, faction.reputation)),
        );
    }
    body.push(String::new());
    body.push("What remains on the body:".to_string());
    if dropped_items.is_empty() {
        body.push("  Nothing worth carrying.".to_string());
    } else {
        body.push(format!(
            "  {}",
            dropped_items
                .iter()
                .map(|item| item.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    DeathView {
        screen: ScreenView {
            title: "DEATH".to_string(),
            subtitle: Some("The body is still. The world is not.".to_string()),
            art: None,
            body,
        },
        character,
        location_name,
        turn: state.character.turn,
        deeds,
        faction_standing,
        dropped_items,
        memory_note: "The next life will know none of this as memory. It can only be discovered."
            .to_string(),
    }
}

#[cfg(test)]
#[path = "../tests/unit/bevy_lifecycle.rs"]
mod tests;
