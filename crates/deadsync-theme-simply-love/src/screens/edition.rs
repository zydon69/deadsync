//! Compact native editor screen. The document and every edit command live in
//! deadsync-editor; this module owns presentation, shortcuts, and exit prompts.
mod assistant_panel;
mod entry;
mod entry_menu;
mod pattern_added;
mod region_selection;
mod selection_settings;
pub use entry::EditorEntryRequest;
mod analysis_panel;
mod attack_view;
mod attacks;
mod audio_output;
mod audio_scope;
mod audio_settings;
mod autogen_expression;
mod autogen_preferences;
mod autogen_source;
mod batch;
mod chart_creation;
mod chart_deletion;
mod chart_details;
mod chart_event_copy;
mod chart_focus;
pub mod chart_list;
mod chart_list_view;
mod chart_offset;
mod chart_order;
mod chart_rating;
mod chart_views;
mod clipboard;
mod command_bindings;
mod dark_settings;
pub mod decoder_transport;
mod density_graph;
mod density_render;
mod density_settings;
mod display_tempo;
mod editor_about;
mod editor_assets;
pub mod editor_help;
mod event_paste;
mod event_selection;
mod external_watch;
mod file_controller;
mod file_menu;
mod file_open_permit;
mod file_platform;
mod file_recent;
mod ftue;
mod general_options;
mod generation_preview_navigation;
mod help;
mod hold_render;
mod hotbar;
pub mod image_previews;
mod key_binding_settings;
mod lane_entry;
mod lane_fake;
pub mod log_view;
mod marker_generation;
mod marker_metadata;
mod minimap;
mod minimap_content_cache;
mod minimap_content_render;
mod minimap_content_scene;
mod minimap_content_state;
mod minimap_mount_layout;
mod minimap_mount_state;
mod minimap_options;
mod minimap_options_draft;
mod minimap_settings;
mod music_file;
mod note_attributes;
mod note_attributes_typed;
mod note_color_settings;
mod note_conversion;
mod note_operation_review;
mod note_owners;
mod notifications;
mod options_values;
mod output_ui;
mod overview_layout;
mod pack_banner;
mod pack_properties;
mod pack_song_list;
mod pack_song_load;
mod pack_song_preference;
mod pack_watch;
mod pattern_actions;
mod pattern_set;
mod performance;
mod playback;
mod player_indicator;
mod preference_numeric;
mod profile_edit;
mod profile_new;
mod profile_order;
mod profile_sort;
mod quick_add;
mod receptor_render;
mod receptor_settings;
mod receptor_views;
mod restore_options;
mod restore_scroll;
mod sample_region;
mod save_as;
mod scroll_modifier_settings;
mod scroll_settings;
mod scroll_values;
mod scroll_wheel;
mod selected_transform_review;
mod shift_all;
mod short_note_render;
mod sm_authoring;
mod snap_controls;
mod song_background;
mod song_properties;
mod song_properties_live;
mod song_properties_metadata;
mod song_timing_chart;
#[cfg(test)]
mod source_chart_text_tests;
mod source_output_order;
mod source_preferences;
#[cfg(test)]
mod source_preview_tests;
mod spacing_view;
mod startup_graphs;
mod stream_description;
mod stream_settings;
mod system_alert;
mod text_entry;
mod text_fields;
mod timing;
mod timing_conversion;
mod ui_dpi;
mod view_layout;
mod view_render;
mod view_render_screen;
mod visual_preferences;
mod waveform;
mod waveform_colors;
mod waveform_settings;
mod window_layout;
mod zoom_settings;
mod zoom_view;

use crate::{act, i18n};
use deadlib_platform::input::{KeyCode, RawKeyboardEvent};
use deadlib_present::{
    actors::Actor,
    space::{screen_height, screen_width},
};
use deadsync_editor::{
    generation::{
        batch_job, clear_patterns,
        config::{PatternConfig, PerformedConfig, PerformedPreset},
        job::{
            ChartOptions, ChartPreview, Job, Phase, ProfileOverrides, Progress, Report,
            TARGET_LAYOUTS,
        },
        pattern_batch,
        pattern_job::{self, Span},
        profile_catalog::{self, BuiltinLabel},
        profiles::Kind as ProfileKind,
    },
    notes::{Kind, ROWS_PER_BEAT},
    workspace::{Command, SNAP_NAMES, SNAP_ROWS, TOOLS, Workspace},
};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

const EMPTY_MENU_KEYS: &[&str] = &[
    "NewChartApply",
    "Undo",
    "Redo",
    "Save",
    "SaveDraft",
    "Recover",
    "Close",
    "PackPropertiesOpen",
    "PackSongsOpen",
    "SaveAsOpen",
    "OutputOpen",
    "FileMenuTitle",
    "DensitySettingsOpen",
    "DarkSettingsOpen",
    "StreamSettingsOpen",
    "DisplayOptionsOpen",
    "GeneralOptionsOpen",
    "LogOpenPanel",
    "EditorHelpOpen",
    "PerformanceOpen",
    "ProfileManagerOpen",
    "AssistantTitle",
];

#[derive(Clone, Copy)]
enum Panel {
    Log,
    Performance(usize),
    Ftue(usize),
    EditorHelp(usize),
    Hotbar(usize),
    EditorAbout(editor_about::AboutView),
    WindowLayout(usize),
    UpdateNotice(usize),
    ExternalFile(usize),
    FileMenu(usize),
    FileOpen(usize),
    FileRecent(usize),
    FileUnsaved(usize),
    FileDiscard,
    FileLoading,
    Analysis,
    ChartList,
    ChartEventCopy,
    PackProperties,
    PackSongList,
    NewChart(usize),
    DeleteChart(usize),
    EmptyMenu(usize),
    OutputSettings(usize),
    OutputLoss(usize),
    SaveAsDestination(usize),
    SaveAsReview(usize),
    SaveAsPending(usize),
    Menu(usize),
    Transforms(usize),
    NoteConversion(usize),
    NoteOperationReview(usize),
    ShiftAll(usize),
    QuickAdd(usize),
    PatternActions(usize),
    SelectedTransformReview(usize),
    TimingConversion(usize),
    NoteAttributes(usize),
    Attacks(usize),
    EventSelection,
    SelectionPresets(usize),
    NoteOwners(usize),
    Unsaved(usize),
    ConfirmDiscard,
    Generation(usize),
    Batch(usize),
    Regeneration(usize),
    PatternSet(usize),
    Pattern(usize),
    Marker(usize),
    Profiles(usize),
    ChartProperties(usize),
    DisplayTempo(usize),
    ProfileEdit(usize),
    ProfileText,
    ProfileSpeed(usize),
    ProfileDefaults(usize),
    ProfileDelete(usize),
    ProfileWeights(usize),
    ChartText(usize),
    SongText(usize),
    SongProperties(usize),
    SongSample(usize),
    AudioSettings(usize),
    ZoomSettings(usize),
    ScrollSettings(usize),
    ScrollValues(usize),
    MinimapSettings(usize),
    MinimapOptions(usize),
    ReceptorSettings(usize),
    GeneralOptions(usize),
    SourcePreferencesImport(usize),
    SourcePreferencesReview(usize),
    OptionsSettings(usize),
    DarkSettings(usize),
    StreamSettings(usize),
    SelectionSettings(usize),
    DensitySettings(usize),
    KeyBindingSettings(usize),
    ScrollModifierSettings(usize),
    NoteColorSettings(usize),
    WaveformSettings(usize),
    WaveformColors(usize),
    Timing(usize),
    TimingMigration(usize),
    SmAuthoring(usize),
    ChartExpression(usize),
    ConversionProfiles(usize),
    ConfirmMarkerDelete,
    Generating,
    GenerationPreview(usize),
}

struct GenerationSettings {
    target: usize,
    preset: usize,
    seed: i32,
    profiles: ProfileOverrides,
    performed_name: Option<Arc<str>>,
    expressed_name: Option<Arc<str>>,
}

const PATTERN_SUBDIVISIONS: [u32; 9] = [1, 2, 3, 4, 6, 8, 12, 16, 48];
const PATTERN_PRESETS: [PerformedPreset; 4] = [
    PerformedPreset::PatternBalanced,
    PerformedPreset::PatternNoCandles,
    PerformedPreset::PatternNoInward,
    PerformedPreset::PatternNoTransitionLimit,
];
struct PatternSettings {
    span: Span,
    subdivision: usize,
    preset: usize,
    seed: i32,
    ignore_distribution: bool,
}
#[derive(Clone, Copy)]
enum ProfileTarget {
    Application,
    Marker,
    Chart,
    Conversion,
    Batch,
}

struct ProfileSettings {
    catalog: profile_catalog::Catalog,
    pattern: Option<usize>,
    performed: Option<usize>,
    expressed: Option<usize>,
}

enum GenerationJob {
    Chart(Job),
    Batch(Job<batch_job::Preview>),
    Pattern(Job<pattern_job::Preview>),
    PatternSet(Job<pattern_batch::Preview>),
    Clear(Job<clear_patterns::Preview>),
}
impl GenerationJob {
    fn cancel(&self) {
        match self {
            Self::Chart(job) => job.cancel(),
            Self::Batch(job) => job.cancel(),
            Self::Pattern(job) => job.cancel(),
            Self::PatternSet(job) => job.cancel(),
            Self::Clear(job) => job.cancel(),
        }
    }
    fn is_cancelled(&self) -> bool {
        match self {
            Self::Chart(job) => job.is_cancelled(),
            Self::Batch(job) => job.is_cancelled(),
            Self::Pattern(job) => job.is_cancelled(),
            Self::PatternSet(job) => job.is_cancelled(),
            Self::Clear(job) => job.is_cancelled(),
        }
    }
    fn progress(&self) -> Progress {
        match self {
            Self::Chart(job) => job.progress(),
            Self::Batch(job) => job.progress(),
            Self::Pattern(job) => job.progress(),
            Self::PatternSet(job) => job.progress(),
            Self::Clear(job) => job.progress(),
        }
    }
    fn poll(&mut self) -> Option<Result<GenerationPreview, deadsync_editor::Error>> {
        match self {
            Self::Chart(job) => job
                .poll()
                .map(|result| result.map(GenerationPreview::Chart)),
            Self::Batch(job) => job
                .poll()
                .map(|result| result.map(|preview| GenerationPreview::Batch { preview, entry: 0 })),
            Self::Pattern(job) => job
                .poll()
                .map(|result| result.map(GenerationPreview::Pattern)),
            Self::PatternSet(job) => job.poll().map(|result| {
                result.map(|preview| GenerationPreview::PatternSet { preview, entry: 0 })
            }),
            Self::Clear(job) => job
                .poll()
                .map(|result| result.map(GenerationPreview::Clear)),
        }
    }
}
enum GenerationPreview {
    Chart(ChartPreview),
    Batch {
        preview: batch_job::Preview,
        entry: usize,
    },
    Pattern(pattern_job::Preview),
    PatternSet {
        preview: pattern_batch::Preview,
        entry: usize,
    },
    Clear(clear_patterns::Preview),
}
impl GenerationPreview {
    fn grid(&self) -> &deadsync_editor::notes::Grid {
        match self {
            Self::Chart(p) => p.grid(),
            Self::Batch { preview, entry } => preview.grid(*entry),
            Self::Pattern(p) => p.grid(),
            Self::PatternSet { preview, .. } => preview.grid(),
            Self::Clear(p) => p.grid(),
        }
    }
    fn layout(&self) -> &str {
        match self {
            Self::Chart(p) => p.target_layout(),
            Self::Batch { preview, .. } => preview.target_layout(),
            Self::Pattern(p) => &p.generated().layout,
            Self::PatternSet { preview, .. } => preview.layout(),
            Self::Clear(p) => p.layout(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApplicationExit {
    Pending,
    Cancelled,
    Ready,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DocumentPresence {
    NoSong,
    Loaded,
}
pub struct State {
    assistant: assistant_panel::Ui,
    document_presence: DocumentPresence,
    entry_menu: Option<entry_menu::Menu>,
    image_preview_identity: u64,
    image_preview_views: Option<[image_previews::PreviewView; 3]>,
    spacing_mode: deadsync_editor::zoom::SpacingMode,
    spacing_preference: deadsync_editor::scroll_preferences::spacing::Preference,
    reverse_display: bool,
    display_options: deadsync_editor::options_preferences::Display,
    options_draft: Option<deadsync_editor::options_preferences::Display>,
    options_field: usize,
    general_options: deadsync_editor::options_preferences::General,
    general_field: usize,
    source_preferences_import: source_preferences::ImportUi,
    startup_graph_index: usize,
    window_layout: window_layout::WindowLayout,
    spacing_cache: Option<spacing_view::Cache>,
    zoom: deadsync_editor::zoom::Manager,
    zoom_epoch: std::time::Instant,
    wheel: scroll_wheel::Runtime,
    zoom_preferences: deadsync_editor::zoom_preferences::Preferences,
    zoom_preferences_draft: Option<deadsync_editor::zoom_preferences::Preferences>,
    zoom_preferences_edit: Option<zoom_settings::Edit>,
    playback: Option<playback::Playing>,
    paused_playback: Option<playback::Paused>,
    focus_position: Option<deadsync_editor::chart_focus::Position>,
    unfocused_music: Option<std::path::PathBuf>,
    audio_backend_available: Option<bool>,
    observed_audio_owner: Option<u64>,
    active_views: Option<deadsync_editor::chart_views::ActiveChartViews>,
    view_inputs: view_render::Cache,
    receptor_views: receptor_views::Runtime,
    receptor_draft: Option<deadsync_editor::receptor_preferences::Preferences>,
    receptor_move: Option<receptor_settings::Movement>,
    dark_preferences: deadsync_editor::dark_preferences::Preferences,
    dark_draft: Option<deadsync_editor::dark_preferences::Preferences>,
    stream_preferences: deadsync_editor::stream_preferences::Preferences,
    stream_draft: Option<deadsync_editor::stream_preferences::Preferences>,
    source_density: density_graph::Runtime,
    chart_details: chart_details::Runtime,
    stream_description: Option<stream_description::Pending>,
    density_draft: Option<density_settings::Draft>,
    note_color_draft: Option<deadsync_editor::note_color_inspector::Draft>,
    lane_input: lane_entry::Runtime,
    minimap: minimap::Navigation,
    note_colors: Arc<deadsync_editor::note_color_preferences::Preferences>,
    hold_colors: deadsync_editor::note_color_palette::Palette,
    scroll_preferences: deadsync_editor::scroll_preferences::Preferences,
    scroll_preferences_draft: Option<deadsync_editor::scroll_preferences::Preferences>,
    audio_preferences: deadsync_editor::audio_preferences::Audio,
    audio_preferences_file: Option<deadsync_editor::audio_preferences::File>,
    audio_preferences_path: Option<std::path::PathBuf>,
    preferences_load_error: Option<Arc<str>>,
    audio_preferences_draft: Option<deadsync_editor::audio_preferences::Audio>,
    audio_numeric_text: Option<String>,
    preference_numeric: Option<preference_numeric::Edit>,
    audio_commands: Vec<deadsync_gameplay::GameplayAudioCommand>,
    audio_session: audio_scope::EditorAudioSession,
    audio_field: usize,
    workspace: Workspace,
    generation: GenerationSettings,
    autogen_preferences: deadsync_editor::autogen_preferences::Preferences,
    autogen_source: autogen_source::Runtime,
    marker_generation: marker_generation::Runtime,
    autogen_expression_back: Option<Panel>,
    profile_sort: profile_sort::Runtime,
    profile_order_culture: Option<String>,
    batch_source: Option<String>,
    batch_inventory: batch::SourceInventory,
    pattern: PatternSettings,
    pattern_set: Option<pattern_set::Settings>,
    marker: Option<deadsync_editor::generation::marker_edit::Draft>,
    pattern_added: pattern_added::Runtime,
    chart_properties: Option<deadsync_editor::chart_properties::Draft>,
    chart_rating_input: Option<String>,
    display_tempo_draft: Option<deadsync_editor::display_tempo::Value>,
    display_tempo_input: Option<(usize, String)>,
    profile_edit: Option<profile_edit::Draft>,
    note_conversion: note_conversion::Settings,
    note_operation_review: note_operation_review::Settings,
    shift_all: shift_all::Settings,
    quick_add: quick_add::Settings,
    pattern_actions: pattern_actions::Settings,
    selected_transform_review: selected_transform_review::Settings,
    timing_conversion: timing_conversion::Settings,
    note_attributes: Option<deadsync_editor::note_attributes::Draft>,
    note_attribute_lane: u16,
    note_attribute_inspector: note_attributes_typed::Inspector,
    note_attribute_typed: bool,
    chart_list_cache: chart_list::Cache,
    chart_list_selection: chart_list::Selection,
    chart_event_copy: Option<chart_event_copy::Settings>,
    chart_event_copy_request: Option<chart_event_copy::Request>,
    log_view: log_view::View,
    performance: performance::Runtime,
    ftue: deadsync_editor::ftue::Preferences,
    editor_external_open: Option<editor_help::ExternalOpen>,
    pack_properties: Option<pack_properties::Settings>,
    pack_banner: pack_banner::Runtime,
    pack_song_list: Option<pack_song_list::Settings>,
    song_open_warnings: Vec<deadsync_editor::chart_order::loadable::Failure>,
    attacks: Option<attacks::Settings>,
    event_selection: Option<event_selection::Settings>,
    region_selection: Option<region_selection::Settings>,
    misc_draft_widgets: Option<region_selection::DraftWidgetCache>,
    selection_preferences: deadsync_editor::selection_preferences::Preferences,
    selection_preferences_draft: Option<deadsync_editor::selection_preferences::Preferences>,
    misc_inventories:
        std::collections::BTreeMap<usize, deadsync_editor::region_selection::inventory::Inventory>,
    attack_clipboard: Option<deadsync_editor::attacks::inspector::Clipboard>,
    attack_view: Option<attack_view::Cache>,
    note_owners: note_owners::Settings,
    profile_saved_choices: Option<profile_edit::Choices>,
    application_profile_created: Option<ProfileKind>,
    profile_preference_history: std::collections::BTreeMap<u64, profile_edit::PreferenceChange>,
    profile_creations:
        std::collections::BTreeMap<u64, (ProfileKind, deadsync_editor::generation::metadata::Guid)>,
    profile_preference_revision: u64,
    profile_preference_serial: u64,
    text_buffer: Option<deadsync_editor::text_buffer::Buffer>,
    text_clipboard_request: Option<clipboard::Request>,
    music_picker_request: Option<music_file::Request>,
    music_picker_pending: Option<music_file::Pending>,
    chart_order_request: Option<chart_order::Request>,
    source_output_order: Option<deadsync_editor::source_output_order::SourceOutputOrder>,
    source_output_request: Option<source_output_order::Request>,
    source_output_request_epoch: std::sync::Arc<()>,
    text_edit_serial: u64,
    song_properties: Option<deadsync_editor::song_properties::Draft>,
    song_timing_request: Option<song_timing_chart::Request>,
    sample_region: Option<sample_region::Cache>,
    waveform: waveform::View,
    waveform_preferences: deadsync_editor::waveform_preferences::Preferences,
    waveform_preferences_draft: Option<deadsync_editor::waveform_preferences::Preferences>,
    timing: Option<timing::Settings>,
    sm_authoring: Option<sm_authoring::Settings>,
    timing_migration: Option<deadsync_editor::timing_edit::migration::Draft>,
    catalog_target: ProfileTarget,
    profile_directory: Option<PathBuf>,
    saved_regions: Vec<(u64, u64)>,
    region_index: deadsync_editor::region_index::RegionIndex,
    signatures: Option<deadsync_editor::timing_edit::signature::Signatures>,
    labels: Option<deadsync_editor::timing_edit::label::Labels>,
    marker_cache: Option<(Arc<[u8]>, u64, usize)>,
    job: Option<GenerationJob>,
    catalog_job: Option<Job<profile_catalog::Catalog>>,
    analysis_job: Option<Job<deadsync_editor::analysis::task::Report>>,
    analysis_report: Option<deadsync_editor::analysis::task::Report>,
    analysis_bin: usize,
    new_chart: Option<chart_creation::Settings>,
    deletion: Option<deadsync_editor::chart_deletion::Draft>,
    profile_selection: Option<ProfileSettings>,
    preview: Option<GenerationPreview>,
    label_preedit: String,
    command_bindings: command_bindings::Runtime,
    key_binding_draft: Option<key_binding_settings::Settings>,
    scroll_modifier_settings: Option<scroll_modifier_settings::Settings>,
    control: bool,
    control_keys: u8,
    notifications: notifications::Notifications,
    system_alert: system_alert::Runtime,
    folder_request: Option<PathBuf>,
    pack_watch: pack_watch::Runtime,
    ui_dpi: Option<deadsync_editor::options_preferences::dpi::Capture>,
    ui_rows: std::cell::RefCell<ui_dpi::Rows>,
    ui_dpi_render_scale: f32,
    ui_dpi_window: [f32; 2],
    ui_dpi_supported: bool,
    shift: bool,
    shift_keys: u8,
    help: bool,
    help_page: usize,
    panel: Option<Panel>,
    status: Arc<str>,
    toolbar: Arc<str>,
    hotbar: hotbar::Runtime,
    chart_label: Arc<str>,
    auto_recovery: deadsync_editor::storage::AutoRecovery,
    save_as: save_as::Ui,
    output_ui: output_ui::Ui,
    file_menu: file_menu::Ui,
    external_watch: external_watch::Runtime,
}

impl State {
    pub fn open(path: &Path, chart: usize) -> Result<Self, deadsync_editor::Error> {
        let context = Self::capture_open_context()?;
        let file =
            Self::open_profiled_file(path, context, deadsync_editor::runtime::configs_dir())?;
        Self::from_workspace(Workspace::from_file(file, chart)?)
    }

    pub fn open_with_profiles(
        path: &Path,
        chart: usize,
        directory: &Path,
    ) -> Result<Self, deadsync_editor::Error> {
        let file = Self::open_profiled_file(path, Self::capture_open_context()?, Some(directory))?;
        let mut state = Self::from_workspace(Workspace::from_file(file, chart)?)?;
        state.profile_directory = Some(directory.to_owned());
        Ok(state)
    }

    fn report_profile_load_repairs(file: &deadsync_editor::storage::FileSession) {
        for repair in file.generation_profile_repairs() {
            log::warn!(
                "Pattern at row {} in chart {} uses unavailable {:?} profile {}; using {}.",
                repair.row,
                repair.chart + 1,
                repair.kind,
                repair.previous,
                repair.replacement
            );
        }
    }
    fn open_profiled_file(
        path: &Path,
        context: deadsync_editor::document::LoadContext,
        directory: Option<&Path>,
    ) -> Result<deadsync_editor::storage::FileSession, deadsync_editor::Error> {
        let mut file = deadsync_editor::storage::FileSession::open_with_context(path, context)?;
        file.resolve_generation_profiles(directory, &std::sync::atomic::AtomicBool::new(false))?;
        file.validate_generation_profiles(&std::sync::atomic::AtomicBool::new(false))?;
        Self::report_profile_load_repairs(&file);
        Ok(file)
    }
    pub fn open_selected(
        path: &Path,
        chart_type: &str,
        difficulty: &str,
        description: &str,
        meter: u32,
    ) -> Result<Self, deadsync_editor::Error> {
        let file = Self::open_profiled_file(
            path,
            Self::capture_open_context()?,
            deadsync_editor::runtime::configs_dir(),
        )?;
        if file
            .session
            .document()
            .charts()
            .iter()
            .all(|c| deadsync_editor::notes::layout_columns(&c.steps_type).is_none())
        {
            return Self::from_workspace(Workspace::from_file(file, 0)?);
        }
        let matches: Vec<_> = file
            .session
            .document()
            .charts()
            .iter()
            .enumerate()
            .filter(|(_, chart)| {
                chart.steps_type == chart_type
                    && chart.difficulty.eq_ignore_ascii_case(difficulty)
                    // The gameplay loader applies SMLoader's ASCII trim to
                    // the menu identity; editor authoring keeps SSC text exact.
                    // Keep all matching candidates so normalization collisions
                    // still fail the unambiguous selection check below.
                    && chart.description.trim_matches(['\r', '\n', '\t', ' ']) == description
                    && chart.meter.parse::<u32>().ok() == Some(meter)
            })
            .map(|(index, _)| index)
            .collect();
        if matches.len() != 1 {
            return Err(deadsync_editor::Error::InvalidEdit(
                "Cannot identify one source chart unambiguously; reload the song selection".into(),
            ));
        }
        Self::from_workspace(Workspace::from_file(file, matches[0])?)
    }

    fn from_workspace(workspace: Workspace) -> Result<Self, deadsync_editor::Error> {
        let target = 0;
        let note_colors = Arc::new(deadsync_editor::note_color_preferences::Preferences::default());
        let hold_colors =
            deadsync_editor::note_color_palette::Palette::capture(Arc::clone(&note_colors))?;
        let mut state = Self {
            assistant: Default::default(),
            document_presence: DocumentPresence::Loaded,
            entry_menu: None,
            spacing_mode: deadsync_editor::zoom::SpacingMode::ConstantTime,
            spacing_preference: Default::default(),
            reverse_display: false,
            display_options: Default::default(),
            options_draft: None,
            options_field: 0,
            general_options: Default::default(),
            general_field: 0,
            source_preferences_import: Default::default(),
            startup_graph_index: 0,
            window_layout: window_layout::WindowLayout::default(),
            spacing_cache: None,
            zoom: Default::default(),
            wheel: Default::default(),
            zoom_preferences: Default::default(),
            zoom_preferences_draft: None,
            zoom_preferences_edit: None,
            zoom_epoch: std::time::Instant::now(),
            playback: None,
            paused_playback: None,
            focus_position: None,
            unfocused_music: None,
            audio_backend_available: None,
            observed_audio_owner: None,
            active_views: None,
            view_inputs: view_render::Cache::default(),
            receptor_views: receptor_views::Runtime::default(),
            receptor_draft: None,
            receptor_move: None,
            dark_preferences: Default::default(),
            dark_draft: None,
            stream_preferences: Default::default(),
            stream_draft: None,
            source_density: Default::default(),
            chart_details: Default::default(),
            stream_description: None,
            density_draft: None,
            note_color_draft: None,
            lane_input: lane_entry::Runtime::default(),
            minimap: Default::default(),
            note_colors,
            hold_colors,
            scroll_preferences: Default::default(),
            scroll_preferences_draft: None,
            audio_preferences: Default::default(),
            audio_preferences_file: None,
            audio_preferences_path: None,
            preferences_load_error: None,
            audio_preferences_draft: None,
            audio_numeric_text: None,
            preference_numeric: None,
            audio_commands: Vec::new(),
            audio_session: Default::default(),
            audio_field: 0,
            autogen_preferences: Default::default(),
            autogen_source: autogen_source::Runtime::default(),
            marker_generation: marker_generation::Runtime::default(),
            autogen_expression_back: None,
            profile_sort: profile_sort::Runtime::default(),
            profile_order_culture: None,
            generation: GenerationSettings {
                target,
                preset: 0,
                seed: 0,
                profiles: ProfileOverrides::default(),
                performed_name: None,
                expressed_name: None,
            },
            batch_source: None,
            batch_inventory: Default::default(),
            pattern_set: None,
            pattern: PatternSettings {
                span: Span {
                    start: 0,
                    end: 192,
                    include_start: true,
                    include_end: true,
                },
                subdivision: 3,
                preset: 0,
                seed: 0,
                ignore_distribution: false,
            },
            marker: None,
            pattern_added: Default::default(),
            chart_properties: None,
            chart_rating_input: None,
            display_tempo_draft: None,
            display_tempo_input: None,
            profile_edit: None,
            note_conversion: Default::default(),
            note_operation_review: Default::default(),
            shift_all: Default::default(),
            quick_add: Default::default(),
            pattern_actions: Default::default(),
            selected_transform_review: Default::default(),
            timing_conversion: Default::default(),
            note_attributes: None,
            note_attribute_lane: 0,
            note_attribute_inspector: Default::default(),
            note_attribute_typed: false,
            chart_list_cache: Default::default(),
            chart_list_selection: Default::default(),
            chart_event_copy: None,
            chart_event_copy_request: None,
            log_view: log_view::View::default(),
            performance: performance::Runtime::default(),
            ftue: deadsync_editor::ftue::Preferences::default(),
            editor_external_open: None,
            pack_properties: None,
            pack_banner: pack_banner::Runtime::default(),
            pack_song_list: None,
            song_open_warnings: Vec::new(),
            attacks: None,
            event_selection: None,
            region_selection: None,
            misc_draft_widgets: None,
            selection_preferences: Default::default(),
            selection_preferences_draft: None,
            misc_inventories: Default::default(),
            attack_clipboard: None,
            attack_view: None,
            note_owners: Default::default(),
            profile_preference_history: Default::default(),
            profile_creations: Default::default(),
            profile_preference_revision: 0,
            profile_preference_serial: 0,
            profile_saved_choices: None,
            application_profile_created: None,
            text_buffer: None,
            text_clipboard_request: None,
            music_picker_request: None,
            music_picker_pending: None,
            chart_order_request: None,
            source_output_order: None,
            source_output_request: None,
            source_output_request_epoch: std::sync::Arc::new(()),
            text_edit_serial: 0,
            image_preview_identity: image_previews::next_document_identity(),
            image_preview_views: None,
            song_properties: None,
            song_timing_request: None,
            sample_region: None,
            waveform: waveform::View::default(),
            waveform_preferences: Default::default(),
            waveform_preferences_draft: None,
            timing: None,
            sm_authoring: None,
            timing_migration: None,
            catalog_target: ProfileTarget::Marker,
            profile_directory: deadsync_editor::runtime::configs_dir().map(Path::to_path_buf),
            saved_regions: Vec::new(),
            region_index: Default::default(),
            signatures: None,
            labels: None,
            marker_cache: None,
            job: None,
            catalog_job: None,
            analysis_job: None,
            analysis_report: None,
            analysis_bin: 0,
            new_chart: None,
            deletion: None,
            profile_selection: None,
            preview: None,
            workspace,
            label_preedit: String::new(),
            command_bindings: Default::default(),
            key_binding_draft: None,
            scroll_modifier_settings: None,
            control: false,
            control_keys: 0,
            notifications: Default::default(),
            system_alert: Default::default(),
            folder_request: None,
            pack_watch: Default::default(),
            ui_dpi: None,
            ui_rows: Default::default(),
            ui_dpi_render_scale: 1.,
            ui_dpi_window: [854., 480.],
            ui_dpi_supported: true,
            shift: false,
            shift_keys: 0,
            help: false,
            help_page: 0,
            panel: None,
            status: i18n::tr("Edition", "Ready"),
            toolbar: Arc::from(""),
            hotbar: Default::default(),
            chart_label: Arc::from(""),
            auto_recovery: Default::default(),
            save_as: Default::default(),
            output_ui: Default::default(),
            file_menu: Default::default(),
            external_watch: Default::default(),
        };
        state.refresh();
        if let Some(path) = deadsync_editor::runtime::preferences_path() {
            if let Err(error) = state.configure_audio_preferences(path) {
                // A rejected file is not an installable application snapshot.
                // Keep its bytes read-only and let Explicit/Empty use defaults.
                state.audio_preferences_path = None;
                state.audio_preferences_file = None;
                state.preferences_load_error = Some(Arc::from(error.to_string()));
                log::warn!("Editor preferences rejected; continuing with defaults: {error}");
                state.status = i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &crate::i18n::editor_error(&error))],
                );
            }
        }
        state.sync_autogen_source();
        Ok(state)
    }

    /// Focus loss cancels transient input state while retaining the editing draft.
    pub fn release_input(&mut self) {
        self.cancel_receptor_move();
        self.finish_preference_numeric();
        self.wheel.cancel();
        if let Some(settings) = self.scroll_modifier_settings.as_mut() {
            settings.release_input();
        }
        self.command_bindings.release_input();
        if let Some(settings) = self.key_binding_draft.as_mut() {
            settings.release_input();
        }
        self.minimap_release_input();
        self.receptor_views.release_input();
        self.lane_entry_release_input();
        self.control = false;
        self.control_keys = 0;
        self.shift = false;
        self.shift_keys = 0;
        self.label_preedit.clear();
        self.text_clipboard_request = None;
        self.music_picker_request = None;
        self.chart_order_request = None;
    }

    pub fn workspace(&self) -> &Workspace {
        &self.workspace
    }

    pub fn is_generating(&self) -> bool {
        self.job.is_some() || self.catalog_job.is_some()
    }
    pub fn generation_report(&self) -> Option<Report> {
        self.preview.as_ref().and_then(|p| match p {
            GenerationPreview::Chart(p) => Some(p.report()),
            _ => None,
        })
    }

    pub fn generation_expression_profile(
        &self,
    ) -> Option<&deadsync_editor::generation::metadata::Guid> {
        self.preview.as_ref().and_then(|preview| match preview {
            GenerationPreview::Chart(preview) => preview.expression_profile(),
            _ => None,
        })
    }

    pub fn generation_performed_profile(
        &self,
    ) -> Option<&deadsync_editor::generation::metadata::Guid> {
        self.preview.as_ref().and_then(|preview| match preview {
            GenerationPreview::Chart(preview) => preview.performed_profile(),
            _ => None,
        })
    }

    pub fn pattern_report(
        &self,
    ) -> Option<(deadsync_editor::generation::pattern_region::Deletions, f64)> {
        self.preview.as_ref().and_then(|p| match p {
            GenerationPreview::Pattern(p) => Some((p.deletions(), p.average_nps())),
            _ => None,
        })
    }

    fn open_pattern(&mut self) {
        let (start, end) = self.workspace.selection().unwrap_or_else(|| {
            let start = self.workspace.row();
            (start, start.saturating_add(ROWS_PER_BEAT * 4))
        });
        self.pattern.span.start = start;
        self.pattern.span.end = end;
        self.panel = Some(Panel::Pattern(0));
        self.status = i18n::tr("Edition", "GenerationOptionsHelp");
    }
    fn start_pattern(&mut self) {
        if !self.current_timing_for_generation() {
            return;
        }
        if self.is_generating() {
            return;
        }
        let options = pattern_job::Options {
            span: self.pattern.span,
            seed: self.pattern.seed,
            expressed: ChartOptions::balanced("dance-single").expressed,
            performed: PerformedConfig::preset(PATTERN_PRESETS[self.pattern.preset]),
            pattern: PatternConfig {
                beat_sub_division: PATTERN_SUBDIVISIONS[self.pattern.subdivision],
                ..PatternConfig::sixteenths()
            },
            ignore_preceding_distribution: self.pattern.ignore_distribution,
        };
        match self
            .workspace
            .persistent_pattern_task(options, self.profile_directory.as_deref())
            .and_then(|task| task.spawn())
        {
            Ok(job) => {
                self.preview = None;
                self.job = Some(GenerationJob::Pattern(job));
                self.panel = Some(Panel::Generating);
                self.status = i18n::tr("Edition", "GenerationPreparing");
            }
            Err(error) => {
                self.status = i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &crate::i18n::editor_error(&error))],
                )
            }
        }
    }

    fn open_marker(&mut self) {
        self.profile_selection = None;
        match self.workspace.edit_saved_pattern() {
            Ok(draft) => {
                self.remember_selected_pattern(draft.start);
                self.marker = Some(draft);
                self.panel = Some(Panel::Marker(0));
                self.status = i18n::tr("Edition", "MarkerHelp");
            }
            Err(error) => {
                self.status = i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &crate::i18n::editor_error(&error))],
                )
            }
        }
    }

    fn open_chart_properties(&mut self) {
        self.finish_preference_numeric();
        if deadsync_editor::timing_edit::migration::needed(self.workspace.file().session.document())
        {
            self.open_timing_migration();
            return;
        }
        match self.workspace.chart_properties() {
            Ok(draft) => {
                self.chart_rating_input = None;
                self.display_tempo_draft = None;
                self.display_tempo_input = None;
                self.status = i18n::tr(
                    "Edition",
                    if draft.format() == deadsync_editor::document::Format::Sm {
                        "ChartPropertiesHelpSm"
                    } else {
                        "ChartPropertiesHelpSsc"
                    },
                );
                self.chart_properties = Some(draft);
                self.panel = Some(Panel::ChartProperties(0));
            }
            Err(error) => {
                self.status = i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &crate::i18n::editor_error(&error))],
                )
            }
        }
    }
    fn normalize_stepf2_chart(&mut self) {
        if self.chart_rating_input.is_some()
            || self
                .chart_properties
                .as_ref()
                .is_some_and(|draft| draft.has_changes())
        {
            self.status = i18n::tr("Edition", "StepF2NormalizePending");
            return;
        }
        self.apply_dialog_operation(
            |workspace| workspace.execute(Command::NormalizeStepF2),
            "StepF2Normalized",
            "StepF2NormalizeUnavailable",
            "StepF2NormalizeFailed",
        );
        if self.panel.is_none() {
            self.chart_properties = None;
            self.chart_rating_input = None;
            self.display_tempo_draft = None;
            self.display_tempo_input = None;
        }
    }
    fn open_chart_expression(&mut self) {
        if self.is_generating() {
            return;
        }
        let Some(draft) = &self.chart_properties else {
            return;
        };
        match self
            .profile_catalog_chart()
            .and_then(|chart| {
                draft.profile_task(
                    &self.workspace.file().session,
                    chart,
                    self.profile_directory.as_deref(),
                )
            })
            .and_then(|task| task.spawn())
        {
            Ok(job) => {
                self.profile_selection = None;
                self.catalog_target = ProfileTarget::Chart;
                self.catalog_job = Some(job);
                self.panel = Some(Panel::Generating);
                self.status = i18n::tr("Edition", "ProfileLoading");
            }
            Err(error) => {
                self.status = i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &crate::i18n::editor_error(&error))],
                )
            }
        }
    }
    fn stage_chart_expression(&mut self) {
        let chart = match self.profile_catalog_chart() {
            Ok(chart) => chart,
            Err(error) => {
                self.status = crate::i18n::editor_error(&error).into();
                return;
            }
        };
        let (Some(settings), Some(draft)) = (&self.profile_selection, &mut self.chart_properties)
        else {
            return;
        };
        let Some(entry) = settings
            .expressed
            .and_then(|index| settings.catalog.entries(ProfileKind::Expressed).get(index))
        else {
            self.status = i18n::tr("Edition", "ChartChooseExpression");
            return;
        };
        match draft.select_expression(
            &self.workspace.file().session,
            chart,
            &settings.catalog,
            &entry.guid,
        ) {
            Ok(()) => {
                self.profile_selection = None;
                if let Some(back) = self.autogen_expression_back {
                    self.apply_chart_properties();
                    if self.chart_properties.is_none() {
                        self.autogen_expression_back = None;
                        self.autogen_source.expression_target = None;
                        self.panel = Some(back);
                        self.status = i18n::tr("Edition", "AutogenSourceExpressionApplied");
                    }
                } else {
                    self.panel = Some(Panel::ChartProperties(0));
                    self.status = i18n::tr("Edition", "ChartExpressionStaged");
                }
            }
            Err(error) => {
                self.status = i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &crate::i18n::editor_error(&error))],
                )
            }
        }
    }
    fn apply_chart_properties(&mut self) {
        let chart = match self.profile_catalog_chart() {
            Ok(chart) => chart,
            Err(error) => {
                self.status = crate::i18n::editor_error(&error).into();
                return;
            }
        };
        if !self.stage_chart_rating() {
            return;
        }
        let Some(draft) = &self.chart_properties else {
            return;
        };
        let presentation = match self.capture_chart_property_presentation() {
            Ok(value) => value,
            Err(error) => {
                self.status = i18n::editor_error(&error).into();
                return;
            }
        };
        let audio = draft.preserves_presentation_audio(self.workspace.file().session.document());
        let position = match presentation
            .as_ref()
            .map(|before| {
                self.workspace
                    .file()
                    .session
                    .chart_properties_edit_position(draft, chart, before.focus())
            })
            .transpose()
        {
            Ok(value) => value,
            Err(error) => {
                self.status = i18n::editor_error(&error).into();
                return;
            }
        };
        match self
            .workspace
            .apply_chart_properties_at_with_presentation_receipt(chart, draft)
        {
            Ok(applied) => {
                if applied.changed() {
                    if let Err(error) = self.finish_chart_property_presentation(
                        presentation,
                        position,
                        chart,
                        audio,
                        &applied,
                    ) {
                        self.status = i18n::editor_error(&error).into();
                        return;
                    }
                }
                self.chart_properties = None;
                self.panel = None;
                self.status = i18n::tr("Edition", "ChartPropertiesApplied");
                self.refresh();
            }
            Err(error) => {
                self.status = i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &crate::i18n::editor_error(&error))],
                )
            }
        }
    }
    fn profile_catalog_context(&self) -> Result<profile_catalog::Context, deadsync_editor::Error> {
        if matches!(self.catalog_target, ProfileTarget::Application) {
            Ok(profile_catalog::Context::Application)
        } else {
            self.profile_catalog_chart()
                .map(profile_catalog::Context::Chart)
        }
    }
    fn profile_catalog_current(&self, catalog: &profile_catalog::Catalog) -> bool {
        self.profile_catalog_context()
            .is_ok_and(|context| catalog.is_current_in(&self.workspace.file().session, context))
    }
    fn open_profile_manager(&mut self) {
        self.open_conversion_profiles_for(ProfileTarget::Application);
    }
    fn open_conversion_profiles(&mut self) {
        self.open_conversion_profiles_for(ProfileTarget::Conversion);
    }
    fn open_conversion_profiles_for(&mut self, target: ProfileTarget) {
        if self.is_generating() {
            return;
        }
        let task = if matches!(target, ProfileTarget::Application) {
            profile_catalog::Task::capture_application(
                &self.workspace.file().session,
                self.profile_directory.as_deref(),
            )
        } else {
            self.capture_autogen_catalog_chart(target)
                .and_then(|source| {
                    profile_catalog::Task::capture(
                        &self.workspace.file().session,
                        source,
                        self.profile_directory.as_deref(),
                    )
                })
        };
        match task.and_then(|task| task.spawn()) {
            Ok(job) => {
                self.profile_selection = None;
                self.catalog_target = target;
                self.catalog_job = Some(job);
                self.panel = Some(Panel::Generating);
                self.status = i18n::tr("Edition", "ProfileLoading");
            }
            Err(error) => {
                self.status = i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &crate::i18n::editor_error(&error))],
                )
            }
        }
    }
    fn stage_conversion_profiles(&mut self) {
        let Some(settings) = &self.profile_selection else {
            return;
        };
        let selected = |kind, index: Option<usize>| match index? {
            0 => Some((None, None)),
            index => settings.catalog.entries(kind).get(index - 1).map(|entry| {
                (
                    Some(entry.guid.clone()),
                    Some(Arc::<str>::from(profile_entry_name(entry))),
                )
            }),
        };
        let (Some((performed, performed_name)), Some((expressed, expressed_name))) = (
            selected(ProfileKind::Performed, settings.performed),
            selected(ProfileKind::Expressed, settings.expressed),
        ) else {
            self.status = i18n::tr("Edition", "ConversionChooseMissing");
            return;
        };
        let source = match self.profile_catalog_chart() {
            Ok(chart) => chart,
            Err(error) => {
                self.status = crate::i18n::editor_error(&error).into();
                return;
            }
        };
        match settings.catalog.conversion(
            &self.workspace.file().session,
            source,
            ProfileOverrides {
                performed,
                expressed,
            },
        ) {
            Ok(profiles) => {
                self.profile_preferences_changed();
                self.generation.profiles = profiles;
                self.generation.performed_name = performed_name;
                self.generation.expressed_name = expressed_name;
                self.publish_autogen_profile_preferences();
                self.profile_selection = None;
                self.panel = Some(self.profile_return_panel());
                self.status = i18n::tr("Edition", "ConversionProfilesStaged");
            }
            Err(error) => {
                self.status = i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &crate::i18n::editor_error(&error))],
                )
            }
        }
    }

    fn profile_return_panel(&self) -> Panel {
        match self.catalog_target {
            ProfileTarget::Application => {
                if !self.has_song() {
                    Panel::FileMenu(17)
                } else if self.workspace.has_chart() {
                    Panel::Menu(34)
                } else {
                    Panel::EmptyMenu(20)
                }
            }
            ProfileTarget::Marker => Panel::Marker(12),
            ProfileTarget::Chart => self
                .autogen_expression_back
                .unwrap_or(Panel::ChartProperties(0)),
            ProfileTarget::Conversion => Panel::Generation(5),
            ProfileTarget::Batch => Panel::Batch(4),
        }
    }

    fn open_marker_profiles(&mut self) {
        if self.is_generating() {
            return;
        }
        let Some(draft) = &self.marker else {
            return;
        };
        match self
            .workspace
            .marker_profile_task(draft, self.profile_directory.as_deref())
            .and_then(|task| task.spawn())
        {
            Ok(job) => {
                self.profile_selection = None;
                self.catalog_target = ProfileTarget::Marker;
                self.catalog_job = Some(job);
                self.panel = Some(Panel::Generating);
                self.status = i18n::tr("Edition", "ProfileLoading");
            }
            Err(error) => {
                self.status = i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &crate::i18n::editor_error(&error))],
                )
            }
        }
    }
    fn stage_marker_profiles(&mut self) {
        let (Some(settings), Some(draft)) = (&self.profile_selection, &mut self.marker) else {
            return;
        };
        let pattern = settings
            .pattern
            .and_then(|index| settings.catalog.entries(ProfileKind::Pattern).get(index));
        let performed = settings
            .performed
            .and_then(|index| settings.catalog.entries(ProfileKind::Performed).get(index));
        let expressed = settings
            .expressed
            .and_then(|index| settings.catalog.entries(ProfileKind::Expressed).get(index));
        let (Some(pattern), Some(performed), Some(expressed)) = (pattern, performed, expressed)
        else {
            self.status = i18n::tr("Edition", "ProfileChooseMissing");
            return;
        };
        match self.workspace.select_marker_generation_profiles(
            draft,
            &settings.catalog,
            &pattern.guid,
            &performed.guid,
            &expressed.guid,
        ) {
            Ok(()) => {
                self.profile_selection = None;
                self.panel = Some(Panel::Marker(12));
                self.status = i18n::tr("Edition", "ProfileStaged");
            }
            Err(error) => {
                self.status = i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &crate::i18n::editor_error(&error))],
                )
            }
        }
    }
    fn poll_profile_catalog(&mut self) {
        let Some(job) = &mut self.catalog_job else {
            return;
        };
        let cancelled = job.is_cancelled();
        let Some(result) = job.poll() else {
            return;
        };
        self.catalog_job = None;
        let saved_choice = self.profile_saved_choices.take();
        self.panel = Some(self.profile_return_panel());
        match result {
            Ok(catalog)
                if self.profile_catalog_current(&catalog)
                    && match self.catalog_target {
                        ProfileTarget::Marker => self.marker.is_some(),
                        ProfileTarget::Chart => self.chart_properties.is_some(),
                        ProfileTarget::Application
                        | ProfileTarget::Conversion
                        | ProfileTarget::Batch => true,
                    } =>
            {
                let (mut pattern, mut performed, mut expressed) = match self.catalog_target {
                    ProfileTarget::Application => (Some(0), Some(0), Some(0)),
                    ProfileTarget::Marker => {
                        let draft = self.marker.as_ref().unwrap();
                        (
                            catalog
                                .entries(ProfileKind::Pattern)
                                .iter()
                                .position(|entry| {
                                    entry.guid == draft.definition.pattern_config_guid
                                }),
                            catalog
                                .entries(ProfileKind::Performed)
                                .iter()
                                .position(|entry| {
                                    entry.guid == draft.definition.performed_chart_config_guid
                                }),
                            catalog
                                .entries(ProfileKind::Expressed)
                                .iter()
                                .position(|entry| entry.guid == draft.expressed_chart_config),
                        )
                    }
                    ProfileTarget::Chart => {
                        let draft = self.chart_properties.as_ref().unwrap();
                        (
                            None,
                            None,
                            catalog
                                .entries(ProfileKind::Expressed)
                                .iter()
                                .position(|entry| &entry.guid == draft.expression()),
                        )
                    }
                    ProfileTarget::Conversion | ProfileTarget::Batch => {
                        let index =
                            |kind, id: &Option<deadsync_editor::generation::metadata::Guid>| {
                                match id {
                                    None => Some(0),
                                    Some(id) => catalog
                                        .entries(kind)
                                        .iter()
                                        .position(|entry| &entry.guid == id)
                                        .map(|index| index + 1),
                                }
                            };
                        (
                            None,
                            index(ProfileKind::Performed, &self.generation.profiles.performed),
                            index(ProfileKind::Expressed, &self.generation.profiles.expressed),
                        )
                    }
                };
                if let Some(choices) = saved_choice {
                    let index = |kind, id: Option<&deadsync_editor::generation::metadata::Guid>| {
                        let offset = usize::from(matches!(
                            self.catalog_target,
                            ProfileTarget::Conversion | ProfileTarget::Batch
                        ));
                        match id {
                            Some(id) => catalog
                                .entries(kind)
                                .iter()
                                .position(|entry| &entry.guid == id)
                                .map(|i| i + offset),
                            None if offset == 1 => Some(0),
                            None => None,
                        }
                    };
                    pattern = index(ProfileKind::Pattern, choices.pattern.as_ref());
                    performed = index(ProfileKind::Performed, choices.performed.as_ref());
                    expressed = index(ProfileKind::Expressed, choices.expressed.as_ref());
                }
                self.status = i18n::tr_fmt(
                    "Edition",
                    match self.catalog_target {
                        ProfileTarget::Application => "ProfileManagerHelp",
                        ProfileTarget::Marker => "ProfilePickerHelp",
                        ProfileTarget::Chart => {
                            if self.autogen_expression_back.is_some() {
                                "AutogenSourceExpressionHelp"
                            } else {
                                "ChartExpressionPickerHelp"
                            }
                        }
                        ProfileTarget::Conversion | ProfileTarget::Batch => {
                            "ConversionProfilesHelp"
                        }
                    },
                    &[("issues", &catalog.issues().len().to_string())],
                );
                self.profile_order_culture = None;
                self.profile_selection = Some(ProfileSettings {
                    catalog,
                    pattern,
                    performed,
                    expressed,
                });
                self.panel = Some(match self.catalog_target {
                    ProfileTarget::Application | ProfileTarget::Marker => Panel::Profiles(0),
                    ProfileTarget::Chart => Panel::ChartExpression(0),
                    ProfileTarget::Conversion | ProfileTarget::Batch => {
                        Panel::ConversionProfiles(0)
                    }
                });
            }
            Ok(_) => self.status = i18n::tr("Edition", "ProfileStale"),
            Err(error) => {
                self.status = if cancelled {
                    i18n::tr("Edition", "GenerationCancelled")
                } else {
                    i18n::tr_fmt(
                        "Edition",
                        "Error",
                        &[("message", &crate::i18n::editor_error(&error))],
                    )
                }
            }
        }
        if let Some(kind) = self.application_profile_created.take() {
            if self.profile_selection.is_some() {
                let back = match self.catalog_target {
                    ProfileTarget::Application | ProfileTarget::Marker => {
                        Panel::Profiles(match kind {
                            ProfileKind::Pattern => 0,
                            ProfileKind::Performed => 1,
                            ProfileKind::Expressed => 2,
                        })
                    }
                    ProfileTarget::Chart => Panel::ChartExpression(0),
                    ProfileTarget::Conversion | ProfileTarget::Batch => {
                        Panel::ConversionProfiles(usize::from(kind == ProfileKind::Expressed))
                    }
                };
                self.open_profile_edit(kind, back);
            }
        }
        if self.autogen_expression_back.is_some()
            && !matches!(self.panel, Some(Panel::ChartExpression(_)))
            && !(matches!(self.catalog_target, ProfileTarget::Chart) && self.profile_edit.is_some())
        {
            let status = self.status.clone();
            self.cancel_autogen_expression();
            self.status = status;
        }
    }

    fn clear_marker_notes(&mut self) {
        if !self.current_timing_for_generation() {
            return;
        }
        if self.is_generating() {
            return;
        }
        let Some(draft) = &self.marker else {
            return;
        };
        if draft.has_changes() {
            self.status = i18n::tr("Edition", "MarkerPending");
            return;
        }
        match self
            .workspace
            .clear_pattern_task(draft, self.profile_directory.as_deref())
            .and_then(|task| task.spawn())
        {
            Ok(job) => {
                self.marker = None;
                self.preview = None;
                self.job = Some(GenerationJob::Clear(job));
                self.panel = Some(Panel::Generating);
                self.status = i18n::tr("Edition", "GenerationPreparing");
            }
            Err(error) => {
                self.status = i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &crate::i18n::editor_error(&error))],
                )
            }
        }
    }
    fn navigate_marker(&mut self, forward: bool) {
        // Source inspector buttons require an existing displayed Pattern.
        let Some(start) = self.marker.as_ref().map(|draft| draft.start) else {
            return;
        };
        self.navigate_marker_from(forward, start);
    }
    fn navigate_native_marker(&mut self, forward: bool) {
        // Native shortcuts also work before an inspector has been opened.
        let start = self
            .marker
            .as_ref()
            .map_or(self.workspace.row(), |draft| draft.start);
        self.navigate_marker_from(forward, start);
    }
    fn navigate_marker_from(&mut self, forward: bool, start: u64) {
        if self
            .marker
            .as_ref()
            .is_some_and(|draft| draft.has_changes())
        {
            self.status = i18n::tr("Edition", "MarkerPending");
            return;
        }
        let result = deadsync_editor::generation::metadata::ChartData::read(
            self.workspace.file().session.document(),
            self.workspace.chart(),
        )
        .map(|data| data.and_then(|data| data.adjacent_marker_at(start as f64, forward)));
        match result {
            Ok(Some(row)) => match self.navigate_wheel_position(false, row as f64, true) {
                Ok(()) => {
                    self.wheel.cancel();
                    self.open_marker();
                    self.refresh();
                }
                Err(error) => self.status = crate::i18n::editor_error(&error).into(),
            },
            Ok(None) => {}
            Err(error) => self.status = crate::i18n::editor_error(&error).into(),
        }
    }

    fn regenerate_saved_pattern(&mut self) {
        if !self.current_timing_for_generation() {
            return;
        }
        if self.is_generating() {
            return;
        }
        let result = if let Some(directory) = &self.profile_directory {
            self.workspace
                .saved_pattern_task_from_directory(directory)
                .and_then(|task| task.spawn())
        } else {
            self.workspace
                .saved_pattern_task(&deadsync_editor::generation::metadata::Registry::builtin())
                .and_then(|task| task.spawn())
        };
        match result {
            Ok(job) => {
                self.preview = None;
                self.job = Some(GenerationJob::Pattern(job));
                self.panel = Some(Panel::Generating);
                self.status = i18n::tr("Edition", "GenerationPreparing");
            }
            Err(error) => {
                self.status = i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &crate::i18n::editor_error(&error))],
                )
            }
        }
    }

    /// Polling is nonblocking and is called by Practice's normal update loop.
    pub fn update(&mut self) {
        self.update_with_time(std::time::Instant::now());
    }

    /// Update using the host's monotonic frame clock, also permitting
    /// deterministic animation checks without sleeps or hardware input.
    pub fn update_with_time(&mut self, now: std::time::Instant) {
        self.poll_assistant();
        self.sync_autogen_source();
        self.update_source_visual_clock(now);
        let recovery = if !self.has_song()
            || self.audio_output_busy()
            || self.save_as_modal()
            || self.file_modal()
        {
            self.auto_recovery.poll_pending()
        } else {
            self.auto_recovery.update(self.workspace.file(), now)
        };
        match recovery {
            Err(error) => self.recovery_error(error),
            Ok(true) => {
                if let Some(error) = self.workspace.file().recovery_durability_warning() {
                    self.status =
                        i18n::tr_fmt("Edition", "RecoveryDurabilityPending", &[("error", &error)]);
                }
            }
            Ok(false) => {}
        }
        self.update_external_watch(now);
        self.update_pack_watch(now);
        self.update_log();
        self.update_pack_banner();
        self.update_wheel(now);
        self.zoom
            .update(now.saturating_duration_since(self.zoom_epoch).as_secs_f64())
            .expect("finite monotonic frame clock");
        if let Err(error) = self.sync_wheel_spacing() {
            self.status = crate::i18n::editor_error(&error).into();
        }
        self.update_receptors(now.saturating_duration_since(self.zoom_epoch).as_secs_f64());
        self.command_bindings_update(now);
        self.poll_pack_song_list();
        self.poll_waveform();
        self.poll_analysis();
        self.poll_chart_details();
        self.poll_source_density();
        self.poll_stream_description();
        if self.catalog_job.is_some() {
            self.poll_profile_catalog();
            return;
        }
        let Some(job) = self.job.as_mut() else {
            return;
        };
        let cancelled = job.is_cancelled();
        if let Some(result) = job.poll() {
            self.job = None;
            let pattern_action_failed = result.is_err();
            match result {
                Ok(preview) => {
                    let batch = matches!(preview, GenerationPreview::Batch { .. });
                    let pattern_set = matches!(preview, GenerationPreview::PatternSet { .. });
                    // Publishing a pattern result is not a navigation intent.
                    // Explicit review-entry navigation owns any requested seek.
                    self.receptor_views.invalidate_preview();
                    self.preview = Some(preview);
                    self.panel = Some(Panel::GenerationPreview(0));
                    self.status = i18n::tr(
                        "Edition",
                        if pattern_set {
                            "PatternSetPreviewHelp"
                        } else if batch {
                            "BatchPreviewHelp"
                        } else {
                            "GenerationPreviewHelp"
                        },
                    );
                }
                Err(error) => {
                    self.panel = None;
                    self.finish_marker_generation(false);
                    self.status = if cancelled {
                        i18n::tr("Edition", "GenerationCancelled")
                    } else {
                        i18n::tr_fmt(
                            "Edition",
                            "Error",
                            &[("message", &crate::i18n::editor_error(&error))],
                        )
                    };
                }
            }
            self.pattern_action_job_finished(pattern_action_failed);
            self.refresh();
        } else if !cancelled {
            let progress = job.progress();
            let phase = match progress.phase {
                Phase::Preparing => "GenerationPreparing",
                Phase::Interpreting => "GenerationInterpreting",
                Phase::Converting
                    if matches!(
                        job,
                        GenerationJob::Pattern(_) | GenerationJob::PatternSet(_)
                    ) =>
                {
                    "PatternGenerating"
                }
                Phase::Converting if matches!(job, GenerationJob::Clear(_)) => "MarkerClearing",
                Phase::Converting => "GenerationConverting",
                Phase::Assembling => "GenerationAssembling",
                Phase::Ready => "GenerationReady",
            };
            self.status = i18n::tr_fmt(
                "Edition",
                if matches!(job, GenerationJob::PatternSet(_)) {
                    "PatternSetProgress"
                } else if matches!(job, GenerationJob::Batch(_)) {
                    "BatchProgress"
                } else {
                    "GenerationProgress"
                },
                &[
                    ("phase", &i18n::tr("Edition", phase)),
                    ("done", &progress.completed.to_string()),
                    ("total", &progress.total.to_string()),
                ],
            );
        }
    }

    fn adjust_generation_setting(&mut self, index: usize, forward: bool) {
        match index {
            0 => {
                self.generation.target = (self.generation.target
                    + if forward { 1 } else { TARGET_LAYOUTS.len() - 1 })
                    % TARGET_LAYOUTS.len();
                self.autogen_preferences.target =
                    deadsync_editor::autogen_preferences::Target::from_layout(
                        TARGET_LAYOUTS[self.generation.target],
                    )
                    .expect("supported target");
            }
            1 => {
                self.profile_preferences_changed();
                self.generation.preset = (self.generation.preset + if forward { 1 } else { 2 }) % 3;
                self.generation.profiles.performed = None;
                self.generation.performed_name = None;
            }
            2 => {
                self.generation.seed =
                    self.generation
                        .seed
                        .wrapping_add(if forward { 1 } else { -1 })
            }
            7 => self.adjust_autogen_source(forward),
            _ => {}
        }
        if index < 2 {
            self.publish_autogen_profile_preferences();
        }
    }

    fn generation_label(&self, index: usize, key: &str) -> Arc<str> {
        let value = match index {
            0 => self
                .autogen_preferences
                .target
                .layout()
                .map(str::to_owned)
                .unwrap_or_else(|_| self.autogen_preferences.target.source_name()),
            1 => self
                .generation
                .performed_name
                .as_ref()
                .map(|name| name.to_string())
                .unwrap_or_else(|| {
                    i18n::tr(
                        "Edition",
                        [
                            "GenerationBalanced",
                            "GenerationStaminaSingle",
                            "GenerationStaminaDouble",
                        ][self.generation.preset],
                    )
                    .to_string()
                }),
            2 => self.generation.seed.to_string(),
            5 => self
                .generation
                .expressed_name
                .as_ref()
                .map(|name| name.to_string())
                .or_else(|| {
                    self.generation
                        .profiles
                        .expressed
                        .as_ref()
                        .map(|guid| guid.to_string())
                })
                .unwrap_or_else(|| i18n::tr("Edition", "AutogenNoExpressionOverride").to_string()),
            6 => self.autogen_source_expression_label(),
            7 => self.autogen_source_label(),
            _ => String::new(),
        };
        if index < 3 || index == 5 || index == 6 || index == 7 {
            i18n::tr_fmt("Edition", key, &[("value", &value)])
        } else {
            i18n::tr("Edition", key)
        }
    }

    fn generation_options(&self) -> Result<ChartOptions, deadsync_editor::Error> {
        let target = self.autogen_preferences.target.layout()?;
        let mut options = ChartOptions::balanced(target);
        options.seed = self.generation.seed;
        options.performed = PerformedConfig::preset(match self.generation.preset {
            1 => PerformedPreset::StaminaSingle,
            2 => PerformedPreset::StaminaDouble,
            _ => PerformedPreset::Balanced,
        });
        Ok(options)
    }

    fn start_generation(&mut self) {
        if !self.current_timing_for_generation() {
            return;
        }
        if self.is_generating() {
            return;
        }
        let options = match self.generation_options() {
            Ok(value) => value,
            Err(_) => {
                self.status = i18n::tr_fmt(
                    "Edition",
                    "AutogenUnsupportedTarget",
                    &[("value", &self.autogen_preferences.target.source_name())],
                );
                return;
            }
        };
        self.sync_autogen_source();
        let Some(source) = self.autogen_source_chart() else {
            self.status = self.autogen_source_label().into();
            return;
        };
        match self
            .workspace
            .generation_task_at_with_profiles(
                source,
                options,
                self.profile_directory.as_deref(),
                self.generation.profiles.clone(),
            )
            .and_then(|task| task.spawn())
        {
            Ok(job) => {
                self.close_generation_source();
                self.preview = None;
                self.job = Some(GenerationJob::Chart(job));
                self.panel = Some(Panel::Generating);
                self.status = i18n::tr("Edition", "GenerationPreparing");
            }
            Err(error) => {
                self.status = i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &crate::i18n::editor_error(&error))],
                )
            }
        }
    }

    fn cancel_generation(&mut self) {
        if let Some(job) = &self.catalog_job {
            job.cancel();
            self.status = i18n::tr("Edition", "GenerationCancelling");
        }
        if let Some(job) = &self.job {
            job.cancel();
            self.status = i18n::tr("Edition", "GenerationCancelling");
        }
    }

    fn has_song(&self) -> bool {
        self.document_presence == DocumentPresence::Loaded
    }
    fn refresh(&mut self) {
        if matches!(self.panel, Some(Panel::Batch(_))) {
            self.refresh_batch_sources();
        }
        if self.preference_numeric.is_some() && !self.preference_numeric_is_current() {
            self.finish_preference_numeric();
        }
        self.sync_autogen_source();
        self.sync_profile_edit_notice();
        self.sync_editor_asset_registration();
        self.publish_source_player_preference();
        self.refresh_minimap_preview();
        self.refresh_source_density();
        self.lane_entry_reconcile();
        self.prepare_lane_draft_policy();
        self.refresh_chart_views();
        self.prepare_view_render();
        self.prepare_receptors();
        self.refresh_spacing_cache();
        self.refresh_misc_inventory();
        self.refresh_attack_view();
        self.refresh_waveform();
        self.refresh_sample_region();
        self.refresh_hotbar_context();
        self.sync_pattern_added_presentation();
        self.sync_attack_presentation();
        if !self.has_song() {
            self.chart_label = i18n::tr("Edition", "FileNoSong");
            self.toolbar = i18n::tr("Edition", "FileNoSongHelp");
            return;
        }
        if !self.workspace.has_chart() {
            self.saved_regions.clear();
            self.region_index = Default::default();
            self.labels = None;
            self.signatures = None;
            self.marker_cache = None;
            self.chart_label = i18n::tr(
                "Edition",
                if self.workspace.file().requires_save_as() {
                    "FileUntitledNoChart"
                } else {
                    "NoActiveChart"
                },
            );
            self.toolbar = i18n::tr_fmt(
                "Edition",
                "NoChartToolbar",
                &[
                    (
                        "dirty",
                        if self.workspace.file().has_unsaved_document() {
                            " *"
                        } else {
                            ""
                        },
                    ),
                    (
                        "save_keys",
                        &self.command_binding_label(
                            deadsync_editor::key_binding_preferences::Action::Save,
                        ),
                    ),
                    (
                        "undo_keys",
                        &self.command_binding_label(
                            deadsync_editor::key_binding_preferences::Action::Undo,
                        ),
                    ),
                    (
                        "new_keys",
                        &self.command_binding_label(
                            deadsync_editor::key_binding_preferences::Action::NewChart,
                        ),
                    ),
                ],
            );
            return;
        }
        let session = &self.workspace.file().session;
        let chart = self.workspace.chart();
        let source = session.document().source();
        if self
            .marker_cache
            .as_ref()
            .is_none_or(|(old, revision, index)| {
                !Arc::ptr_eq(old, source) || *revision != session.revision() || *index != chart
            })
        {
            self.labels = deadsync_editor::timing_edit::label::Labels::from_document(
                session.document(),
                chart,
            )
            .ok();
            self.signatures = deadsync_editor::timing_edit::signature::Signatures::from_document(
                session.document(),
                chart,
            )
            .ok();
            self.saved_regions =
                deadsync_editor::generation::metadata::ChartData::read(session.document(), chart)
                    .ok()
                    .flatten()
                    .and_then(|data| data.patterns)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(row, marker)| (row, row + marker.length))
                    .collect();
            self.region_index =
                deadsync_editor::region_index::RegionIndex::new(self.saved_regions.clone())
                    .expect("validated pattern metadata regions");
            self.marker_cache = Some((Arc::clone(source), session.revision(), chart));
        }
        let dirty = if self.workspace.file().has_unsaved_document() {
            " *"
        } else {
            ""
        };
        self.toolbar = i18n::tr_fmt(
            "Edition",
            "Toolbar",
            &[
                (
                    "save_keys",
                    &self.command_binding_label(
                        deadsync_editor::key_binding_preferences::Action::Save,
                    ),
                ),
                (
                    "undo_keys",
                    &self.command_binding_label(
                        deadsync_editor::key_binding_preferences::Action::Undo,
                    ),
                ),
                ("dirty", dirty),
                (
                    "beat",
                    &format!(
                        "{:.3}",
                        self.playback_position()
                            .map_or(self.workspace.row() as f64, |(_, row)| row)
                            / ROWS_PER_BEAT as f64
                    ),
                ),
                (
                    "snap",
                    &if SNAP_ROWS[self.workspace.snap()] == 0 {
                        i18n::tr("Edition", "SnapOff").to_string()
                    } else {
                        SNAP_NAMES[self.workspace.snap()].to_string()
                    },
                ),
                ("player", &(self.workspace.player() + 1).to_string()),
                (
                    "tool",
                    &i18n::tr("Edition", tool_key(self.workspace.tool())),
                ),
            ],
        );
        let chart = &self.workspace.file().session.document().charts()[self.workspace.chart()];
        let identity = deadsync_editor::chart_identity::Identity::read(
            self.workspace.file().session.document(),
            self.workspace.chart(),
        )
        .ok();
        let difficulty = identity.as_ref().map_or(chart.difficulty.as_str(), |v| {
            v.difficulty().map_or(v.raw_difficulty(), |d| d.as_str())
        });
        let rating = identity
            .as_ref()
            .map_or_else(|| chart.meter.clone(), |v| v.rating().to_string());
        self.chart_label = Arc::from(format!(
            "{} / {}   {}   {}   [{}]",
            self.workspace.chart() + 1,
            self.workspace.file().session.document().charts().len(),
            chart.steps_type,
            difficulty,
            rating
        ));
    }

    fn apply_dialog_transform(
        &mut self,
        transform: deadsync_editor::transform::Transform,
        applied: &str,
        unchanged: &str,
        failed: &str,
    ) {
        self.apply_dialog_operation(
            |workspace| workspace.execute(Command::Transform(transform)),
            applied,
            unchanged,
            failed,
        );
    }
    fn apply_dialog_operation(
        &mut self,
        operation: impl FnOnce(&mut Workspace) -> Result<(), deadsync_editor::Error>,
        applied: &str,
        unchanged: &str,
        failed: &str,
    ) {
        let revision = self.workspace.file().session.revision();
        match operation(&mut self.workspace) {
            Ok(()) => {
                self.sync_event_selection_history();
                if self.workspace.file().session.revision() == revision {
                    self.status = i18n::tr("Edition", unchanged);
                } else {
                    self.panel = None;
                    self.status = i18n::tr("Edition", applied);
                }
            }
            Err(_) => self.status = i18n::tr("Edition", failed),
        }
        self.refresh();
    }

    fn command(&mut self, command: Command) {
        if !self.wheel_intent_guard() {
            return;
        }
        if self.audio_output_busy() {
            self.status = i18n::tr("Edition", "AudioOutputBusy");
            return;
        }
        if !self.has_song() && !self.is_application_history_command(command) {
            self.status = i18n::tr("Edition", "FileNoSongHelp");
            return;
        }
        if (self.file_io_active() || self.auto_recovery.is_pending())
            && matches!(
                command,
                Command::Save | Command::SaveRecovery | Command::Recover
            )
        {
            self.queue_system_alert(system_alert::Refusal::FileIoBusy);
            self.status = i18n::tr("Edition", "FileBusy");
            return;
        }
        if self.save_as_modal()
            && matches!(
                command,
                Command::Save | Command::SaveRecovery | Command::Recover
            )
        {
            self.status = i18n::tr("Edition", "SaveAsBusy");
            return;
        }
        if matches!(
            command,
            Command::Save | Command::SaveRecovery | Command::Recover
        ) && self.save_as_pending_guard()
        {
            return;
        }
        if matches!(command, Command::Save) && self.workspace.file().requires_save_as() {
            self.open_save_as();
            return;
        }
        self.lane_entry_command(command);
        if matches!(command, Command::Recover)
            && (self.pack_has_unsaved_changes() || self.pack_has_pending_durability())
        {
            self.open_pack_properties();
            self.status = i18n::tr("Edition", "PackRecoveryBlocked");
            return;
        }
        if matches!(
            command,
            Command::Move(_)
                | Command::Seek(_)
                | Command::PreviousMeasure
                | Command::NextMeasure
                | Command::PreviousLabel
                | Command::NextLabel
                | Command::SelectChart(_)
                | Command::Recover
        ) {
            self.receptor_views.reset();
        }
        // Explicit edit/cursor intentions reset fractional transport anchors,
        // including Seek(0) when a negative anchor already clamps to row zero.
        // Preference history and generic refresh retain the musical position.
        if matches!(
            command,
            Command::Move(_)
                | Command::Seek(_)
                | Command::PreviousMeasure
                | Command::NextMeasure
                | Command::PreviousLabel
                | Command::NextLabel
                | Command::SelectChart(_)
                | Command::Place(_)
                | Command::Delete
                | Command::Cut
                | Command::Paste
                | Command::CutEvents
                | Command::Transform(_)
                | Command::Recover
        ) {
            self.wheel.cancel();
            self.focus_position = None;
        }
        if matches!(command, Command::PasteEvents) {
            self.paste_selected_events();
            return;
        }
        if matches!(command, Command::Undo | Command::Redo)
            && self
                .workspace
                .file()
                .session
                .history_changes_pack_properties(matches!(command, Command::Redo))
        {
            self.apply_pack_properties_history(matches!(command, Command::Redo));
            return;
        }
        if matches!(command, Command::Undo | Command::Redo)
            && self
                .workspace
                .file()
                .session
                .chart_properties_history_chart(matches!(command, Command::Redo))
                .is_some()
        {
            self.apply_chart_properties_history(matches!(command, Command::Redo));
            return;
        }
        if matches!(command, Command::Undo | Command::Redo)
            && self
                .workspace
                .file()
                .session
                .history_changes_chart_event_copy(matches!(command, Command::Redo))
        {
            self.apply_chart_event_copy_history(matches!(command, Command::Redo));
            return;
        }
        if matches!(command, Command::Undo | Command::Redo)
            && self
                .workspace
                .file()
                .session
                .history_preserves_song_properties_metadata(matches!(command, Command::Redo))
        {
            self.apply_song_properties_metadata_history(matches!(command, Command::Redo));
            return;
        }
        if matches!(command, Command::Undo | Command::Redo)
            && self
                .workspace
                .file()
                .session
                .history_preserves_marker_metadata(matches!(command, Command::Redo))
        {
            self.apply_marker_metadata_history(matches!(command, Command::Redo));
            return;
        }
        if matches!(command, Command::Undo | Command::Redo)
            && self
                .workspace
                .file()
                .session
                .history_changes_song_properties_live(matches!(command, Command::Redo))
        {
            self.apply_live_song_properties_history(matches!(command, Command::Redo));
            return;
        }
        if matches!(command, Command::Undo | Command::Redo)
            && self
                .workspace
                .file()
                .session
                .history_changes_timing_edit(matches!(command, Command::Redo))
        {
            self.apply_live_timing_history(matches!(command, Command::Redo));
            return;
        }
        if matches!(command, Command::Undo | Command::Redo)
            && self
                .workspace
                .file()
                .session
                .history_preserves_timing_migration(matches!(command, Command::Redo))
        {
            self.apply_timing_migration_history(matches!(command, Command::Redo));
            return;
        }
        if matches!(command, Command::Save) {
            self.output_save_current(false);
            return;
        }
        if matches!(command, Command::Undo | Command::Redo)
            && self
                .workspace
                .file()
                .session
                .history_changes_sm_authoring(matches!(command, Command::Redo))
        {
            self.sm_authoring_history(matches!(command, Command::Redo));
            return;
        }
        if matches!(command, Command::Undo | Command::Redo)
            && self
                .workspace
                .file()
                .session
                .song_timing_history_preserves_presentation(matches!(command, Command::Redo))
        {
            self.apply_song_timing_history(matches!(command, Command::Redo));
            return;
        }
        if ((matches!(command, Command::Undo)
            && self
                .workspace
                .file()
                .session
                .undo_changes_receptor_preferences())
            || (matches!(command, Command::Redo)
                && self
                    .workspace
                    .file()
                    .session
                    .redo_changes_receptor_preferences()))
            && !self.wheel_intent_guard()
        {
            return;
        }
        if matches!(command, Command::Undo | Command::Redo) {
            match self.capture_application_preferences_file() {
                Ok(file) => self.workspace.capture_source_preferences_context(&file),
                Err(error) => {
                    self.status = i18n::editor_error(&error).into();
                    return;
                }
            }
        }
        // Application-only history keeps the content token and its current
        // presentation intact; capturing a fallback row would manufacture a
        // focus anchor when none existed before the global preference edit.
        let history_anchor = if matches!(command, Command::Undo | Command::Redo)
            && !self.is_application_history_command(command)
        {
            self.capture_history_row_anchor()
        } else {
            None
        };
        let structural_presentation = if matches!(command, Command::Undo | Command::Redo)
            && self
                .workspace
                .file()
                .session
                .history_changes_chart_set(matches!(command, Command::Redo))
        {
            match self.capture_structural_chart_presentation() {
                Ok(value) => Some(value),
                Err(error) => {
                    self.status = i18n::editor_error(&error).into();
                    return;
                }
            }
        } else {
            None
        };
        let before_revision = self.workspace.file().session.revision();
        match self.workspace.execute(command) {
            Ok(()) => {
                if let Some(presentation) = structural_presentation {
                    if let Err(error) = self.finish_structural_chart_presentation(presentation) {
                        self.status = i18n::editor_error(&error).into();
                        self.refresh();
                        return;
                    }
                }
                if matches!(command, Command::Recover) {
                    Self::report_profile_load_repairs(self.workspace.file());
                    self.profile_preference_history.clear();
                    self.profile_creations.clear();
                }
                if let Err(error) = self.sync_source_preferences_history() {
                    self.status = i18n::editor_error(&error).into();
                    self.refresh();
                    return;
                }
                self.sync_audio_preferences_history();
                self.sync_receptor_preferences_history();
                if let Err(error) = self.sync_restore_options_history() {
                    self.status = i18n::tr_fmt(
                        "Edition",
                        "GeneralOptionsSaveFailedReason",
                        &[("error", &crate::i18n::editor_error(&error))],
                    );
                    self.refresh();
                    return;
                }
                if let Err(error) = self.sync_restore_scroll_history() {
                    self.status = i18n::tr_fmt(
                        "Edition",
                        "ScrollRestoreFailedReason",
                        &[("error", &i18n::editor_error(&error))],
                    );
                    self.refresh();
                    return;
                }
                self.sync_general_options_history();
                self.sync_display_options_history();
                self.sync_dark_preferences_history();
                self.sync_visual_preferences_history();
                if let Err(error) = self.sync_scroll_preferences_history() {
                    self.status = i18n::tr_fmt(
                        "Edition",
                        "ScrollRestoreFailedReason",
                        &[("error", &i18n::editor_error(&error))],
                    );
                    self.refresh();
                    return;
                }
                self.sync_selection_preferences_history();
                self.sync_stream_preferences_history();
                if let Err(error) = self.sync_performance_history() {
                    self.status = i18n::tr_fmt(
                        "Edition",
                        "PerformanceSaveFailed",
                        &[("error", &i18n::editor_error(&error))],
                    );
                    self.refresh();
                    return;
                }
                self.sync_event_selection_history();
                self.sync_density_preferences_history();
                self.sync_note_color_preferences_history();
                self.sync_key_binding_preferences_history();
                self.restore_profile_preferences(command, before_revision);
                self.status = match command {
                    Command::Save => i18n::tr("Edition", "Saved"),
                    Command::SaveRecovery => {
                        if let Some(error) = self.workspace.file().recovery_durability_warning() {
                            i18n::tr_fmt(
                                "Edition",
                                "RecoveryDurabilityPending",
                                &[("error", &error)],
                            )
                        } else {
                            i18n::tr("Edition", "DraftSaved")
                        }
                    }
                    Command::Recover => i18n::tr("Edition", "DraftRecovered"),
                    Command::DuplicateChart => i18n::tr("Edition", "ChartDuplicated"),
                    _ => i18n::tr("Edition", "Ready"),
                }
            }
            Err(error) => {
                self.status = i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &crate::i18n::editor_error(&error))],
                )
            }
        }
        self.sync_profile_edit_notice();
        if let Some(anchor) = history_anchor {
            if let Err(error) = self.restore_history_row_anchor(anchor) {
                self.status = i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &i18n::editor_error(&error))],
                );
            }
        }
        self.refresh();
    }

    /// The enclosing Practice screen ignores its logical pad navigation while
    /// this screen is open, so an Escape cannot silently abandon edited data.
    /// Returns true only after an explicit, safe close decision.
    pub fn raw_key(&mut self, event: &RawKeyboardEvent) -> bool {
        if self.entry_menu.is_some() && self.panel.is_none() {
            return self.entry_menu_key(event);
        }
        if self.assistant.open {
            self.command_bindings_observe(event);
            self.assistant_key(event);
            return false;
        }
        self.system_alert_modal_transition();
        let result = self.raw_key_with_system_alert(event);
        self.system_alert_modal_transition();
        result
    }
    fn raw_key_with_system_alert(&mut self, event: &RawKeyboardEvent) -> bool {
        if self.preference_numeric.is_some() {
            self.preference_numeric_raw_key(event);
            return false;
        }
        if event.pressed
            && !event.repeat
            && event.code == KeyCode::F5
            && deadsync_editor::audio_preferences::durability::has_pending_publications()
        {
            self.release_input();
            if self.retry_preferences_durability() {
                self.status = i18n::tr("Edition", "PreferencesSyncComplete");
            }
            return true;
        }
        if self.audio_output_busy() && event.pressed {
            self.status = i18n::tr("Edition", "AudioOutputBusy");
            return false;
        }
        self.command_bindings_observe(event);
        self.update_receptor_move();
        // Navigation between UI rows, dismiss/help and physical modifier state
        // remain available after a persistence refusal. No failed input is queued.
        if event.pressed
            && !event.repeat
            && !matches!(
                event.code,
                KeyCode::ArrowUp
                    | KeyCode::ArrowDown
                    | KeyCode::Tab
                    | KeyCode::Escape
                    | KeyCode::F1
                    | KeyCode::ShiftLeft
                    | KeyCode::ShiftRight
                    | KeyCode::ControlLeft
                    | KeyCode::ControlRight
                    | KeyCode::AltLeft
                    | KeyCode::AltRight
                    | KeyCode::SuperLeft
                    | KeyCode::SuperRight
            )
            && !self.wheel_intent_guard()
        {
            return false;
        }
        if event.pressed && self.ui_dpi_key(event.code) {
            return false;
        }
        self.receptor_modifiers(event);
        if self.lane_entry_before_key(event) {
            return false;
        }
        match event.code {
            KeyCode::ControlLeft
            | KeyCode::ControlRight
            | KeyCode::SuperLeft
            | KeyCode::SuperRight => {
                let bit = match event.code {
                    KeyCode::ControlLeft => 1,
                    KeyCode::ControlRight => 2,
                    KeyCode::SuperLeft => 4,
                    KeyCode::SuperRight => 8,
                    _ => unreachable!(),
                };
                if event.pressed {
                    self.control_keys |= bit;
                } else {
                    self.control_keys &= !bit;
                }
                self.control = self.control_keys != 0;
                self.command_bindings_key(event);
                self.key_binding_capture_event(event);
                return self.take_file_close();
            }
            KeyCode::ShiftLeft | KeyCode::ShiftRight => {
                let bit = if event.code == KeyCode::ShiftLeft {
                    1
                } else {
                    2
                };
                if event.pressed {
                    self.shift_keys |= bit;
                } else {
                    self.shift_keys &= !bit;
                }
                self.shift = self.shift_keys != 0;
                self.command_bindings_key(event);
                self.key_binding_capture_event(event);
                return self.take_file_close();
            }
            _ => {}
        }
        let binding_consumed = self.command_bindings_key(event);
        if self.key_binding_capture_event(event) || binding_consumed {
            return self.take_file_close();
        }
        if self.help && self.panel.is_none() {
            self.help_key(event);
            return false;
        }
        if self.minimap_key(event) {
            return false;
        }
        if !event.pressed {
            return false;
        }
        if !self.label_preedit.is_empty() {
            return false;
        }
        let repeating_label =
            self.wants_text_input() && matches!(event.code, KeyCode::Backspace | KeyCode::Delete);
        let repeating_text_cursor = matches!(
            self.panel,
            Some(
                Panel::FileOpen(0)
                    | Panel::SaveAsDestination(0)
                    | Panel::ChartText(_)
                    | Panel::SongText(_)
                    | Panel::NoteAttributes(_)
                    | Panel::Attacks(_)
                    | Panel::ProfileText
                    | Panel::PackProperties
            )
        ) && matches!(
            event.code,
            KeyCode::ArrowLeft | KeyCode::ArrowRight | KeyCode::Home | KeyCode::End
        );
        let repeating_analysis = matches!(self.panel, Some(Panel::Analysis))
            && matches!(event.code, KeyCode::ArrowLeft | KeyCode::ArrowRight);
        let repeating_note_color = matches!(self.panel, Some(Panel::NoteColorSettings(1..=3)))
            && self
                .note_color_draft
                .as_ref()
                .is_some_and(|d| d.field() <= 30)
            && matches!(event.code, KeyCode::ArrowLeft | KeyCode::ArrowRight);
        let repeating_offset = matches!(
            self.panel,
            Some(
                Panel::MinimapSettings(1 | 2)
                    | Panel::MinimapOptions(3..=6 | 8 | 10 | 12)
                    | Panel::ChartProperties(2 | 8)
                    | Panel::SongProperties(0 | 4)
                    | Panel::SongSample(0 | 1 | 2)
                    | Panel::AudioSettings(0 | 1)
                    | Panel::ZoomSettings(0..=2)
                    | Panel::WaveformSettings(2 | 3 | 8 | 10..=12)
                    | Panel::WaveformColors(1..=13)
            )
        ) && matches!(event.code, KeyCode::ArrowLeft | KeyCode::ArrowRight);
        if event.repeat
            && !repeating_offset
            && !repeating_note_color
            && !repeating_label
            && !repeating_text_cursor
            && !repeating_analysis
            && !matches!(
                event.code,
                KeyCode::ArrowUp | KeyCode::ArrowDown | KeyCode::PageUp | KeyCode::PageDown
            )
        {
            return false;
        }
        if self.panel.is_some() {
            let close = self.panel_key(event.code);
            return close || self.take_file_close();
        }
        if !self.workspace.has_chart() {
            self.stop_audio();
            return self.no_chart_key(event.code);
        }
        // All note entry, including explicit native tools, is owned by
        // configurable Arrow callbacks above. Unassigned digits do nothing.
        false
    }

    pub(super) fn request_close(&mut self) -> bool {
        if self.save_as_pending_guard() {
            return false;
        }
        self.request_file_close()
    }

    fn panel_key(&mut self, code: KeyCode) -> bool {
        if self.receptor_move.is_some() {
            if let Some(Panel::ReceptorSettings(index)) = self.panel {
                self.receptor_settings_key(index, code);
                return false;
            }
        }
        if self.preference_numeric_key(code) {
            return false;
        }
        if self.ui_dpi_key(code) {
            return false;
        }
        self.reset_ui_manual_vertical();
        let panel = self.panel.unwrap();
        if self.profile_sort_key(panel, code) {
            return false;
        }
        if let Panel::Ftue(index) = panel {
            self.ftue_key(index, code);
            return false;
        }
        if let Panel::SmAuthoring(index) = panel {
            self.sm_authoring_key(index, code);
            return false;
        }
        if let Panel::Performance(index) = panel {
            self.performance_key(index, code);
            return false;
        }
        if matches!(panel, Panel::Log) {
            self.log_key(code);
            return false;
        }
        if let Panel::WindowLayout(index) = panel {
            self.window_layout_key(index, code);
            return false;
        }
        if let Panel::EditorHelp(index) = panel {
            self.editor_help_key(index, code);
            return false;
        }
        if let Panel::Hotbar(index) = panel {
            self.hotbar_key(index, code);
            return false;
        }
        if let Panel::EditorAbout(view) = panel {
            self.editor_about_key(view, code);
            return false;
        }
        if let Panel::UpdateNotice(index) = panel {
            self.update_notice_key(index, code);
            return false;
        }
        if let Panel::ExternalFile(index) = panel {
            self.external_file_key(index, code);
            return false;
        }
        if matches!(panel, Panel::Regeneration(_)) && code == KeyCode::F8 {
            self.open_pattern_actions(false);
            return false;
        }
        if matches!(panel, Panel::Transforms(_)) && code == KeyCode::F4 {
            self.open_shift_all();
            return false;
        }
        if matches!(panel, Panel::Transforms(_)) && code == KeyCode::F8 {
            self.open_selected_transform_review(false);
            return false;
        }
        if let Panel::FileMenu(index)
        | Panel::FileOpen(index)
        | Panel::FileRecent(index)
        | Panel::FileUnsaved(index) = panel
        {
            return self.file_menu_key(index, code);
        }
        if matches!(panel, Panel::FileDiscard | Panel::FileLoading) {
            return self.file_menu_key(0, code);
        }
        if let Panel::OutputSettings(index) | Panel::OutputLoss(index) = panel {
            self.output_key(index, code);
            return false;
        }
        if let Panel::SaveAsDestination(index)
        | Panel::SaveAsReview(index)
        | Panel::SaveAsPending(index) = panel
        {
            self.save_as_key(index, code);
            return false;
        }
        if matches!(panel, Panel::PackSongList) {
            self.pack_song_list_key(code);
            return false;
        }
        if matches!(panel, Panel::PackProperties) {
            self.pack_properties_key(code);
            return false;
        }
        if matches!(panel, Panel::ChartEventCopy) {
            self.chart_event_copy_key(code);
            return false;
        }
        if matches!(panel, Panel::ChartList) {
            self.chart_list_key(code);
            return false;
        }
        if matches!(panel, Panel::EventSelection) {
            self.event_selection_key(code);
            return false;
        }
        if let Panel::Attacks(index) = panel {
            self.attacks_key(index, code);
            return false;
        }
        if let Panel::NoteAttributes(index) = panel {
            self.note_attributes_key(index, code);
            return false;
        }
        if let Panel::NoteOwners(index) = panel {
            self.note_owners_key(index, code);
            return false;
        }
        if let Panel::SelectionPresets(index) = panel {
            self.selection_presets_key(index, code);
            return false;
        }
        if let Panel::TimingConversion(index) = panel {
            self.timing_conversion_key(index, code);
            return false;
        }
        if let Panel::SelectedTransformReview(index) = panel {
            self.selected_transform_review_key(index, code);
            return false;
        }
        if let Panel::PatternActions(index) = panel {
            self.pattern_actions_key(index, code);
            return false;
        }
        if let Panel::QuickAdd(index) = panel {
            self.quick_add_key(index, code);
            return false;
        }
        if let Panel::ShiftAll(index) = panel {
            self.shift_all_key(index, code);
            return false;
        }
        if let Panel::NoteOperationReview(index) = panel {
            self.note_operation_review_key(index, code);
            return false;
        }
        if let Panel::NoteConversion(index) = panel {
            self.note_conversion_key(index, code);
            return false;
        }
        if let Panel::ProfileWeights(index) = panel {
            self.profile_weights_key(index, code);
            return false;
        }
        if let Panel::ProfileDelete(index) = panel {
            self.profile_delete_key(index, code);
            return false;
        }
        if let Panel::ProfileDefaults(index) = panel {
            self.profile_defaults_key(index, code);
            return false;
        }
        if let Panel::ProfileSpeed(index) = panel {
            self.profile_speed_key(index, code);
            return false;
        }
        if matches!(panel, Panel::ProfileText) {
            self.profile_text_key(code);
            return false;
        }
        if let Panel::ProfileEdit(index) = panel {
            self.profile_edit_key(index, code);
            return false;
        }
        if let Panel::DisplayTempo(index) = panel {
            self.display_tempo_key(index, code);
            return false;
        }
        if let Panel::ChartText(index) | Panel::SongText(index) = panel {
            self.text_field_key(index, code);
            return false;
        }
        if let Panel::WaveformColors(index) = panel {
            self.waveform_colors_key(index, code);
            return false;
        }
        if let Panel::WaveformSettings(index) = panel {
            self.waveform_settings_key(index, code);
            return false;
        }
        if let Panel::NoteColorSettings(index) = panel {
            self.note_color_settings_key(index, code);
            return false;
        }
        if let Panel::ScrollModifierSettings(index) = panel {
            self.scroll_modifier_key(index, code);
            return false;
        }
        if let Panel::KeyBindingSettings(index) = panel {
            self.key_binding_settings_key(index, code);
            return false;
        }
        if let Panel::DensitySettings(index) = panel {
            self.density_settings_key(index, code);
            return false;
        }
        if let Panel::StreamSettings(index) = panel {
            self.stream_settings_key(index, code);
            return false;
        }
        if let Panel::SelectionSettings(index) = panel {
            self.selection_settings_key(index, code);
            return false;
        }
        if let Panel::SourcePreferencesImport(index) | Panel::SourcePreferencesReview(index) = panel
        {
            self.source_preferences_key(index, code);
            return false;
        }
        if let Panel::GeneralOptions(index) = panel {
            self.general_options_key(index, code);
            return false;
        }
        if let Panel::OptionsSettings(index) = panel {
            self.display_options_key(index, code);
            return false;
        }
        if let Panel::DarkSettings(index) = panel {
            self.dark_settings_key(index, code);
            return false;
        }
        if let Panel::ReceptorSettings(index) = panel {
            self.receptor_settings_key(index, code);
            return false;
        }
        if let Panel::MinimapOptions(index) = panel {
            self.minimap_options_key(index, code);
            return false;
        }
        if let Panel::MinimapSettings(index) = panel {
            self.minimap_settings_key(index, code);
            return false;
        }
        if let Panel::ScrollValues(index) = panel {
            self.scroll_values_key(index, code);
            return false;
        }
        if let Panel::ScrollSettings(index) = panel {
            self.scroll_settings_key(index, code);
            return false;
        }
        if let Panel::ZoomSettings(index) = panel {
            self.zoom_settings_key(index, code);
            return false;
        }
        if let Panel::AudioSettings(index) = panel {
            self.audio_settings_key(index, code);
            return false;
        }
        if let Panel::SongSample(index) = panel {
            self.song_sample_key(index, code);
            return false;
        }
        if matches!(panel, Panel::Analysis) {
            return self.analysis_key(code);
        }
        if matches!(panel, Panel::Generating) {
            if matches!(code, KeyCode::Escape | KeyCode::Enter) {
                self.cancel_generation();
            }
            return false;
        }
        if matches!(panel, Panel::GenerationPreview(_))
            && matches!(
                code,
                KeyCode::PageUp | KeyCode::PageDown | KeyCode::Home | KeyCode::End
            )
        {
            if let Err(error) = self.navigate_generation_preview(code) {
                self.status = i18n::editor_error(&error).into();
                return false;
            }
            self.status = i18n::tr(
                "Edition",
                match self.preview {
                    Some(GenerationPreview::PatternSet { .. }) => "PatternSetPreviewHelp",
                    Some(GenerationPreview::Batch { .. }) => "BatchPreviewHelp",
                    _ => "GenerationPreviewHelp",
                },
            );
            return false;
        }
        if code == KeyCode::Escape {
            let discarded_preview = matches!(panel, Panel::GenerationPreview(_));
            if matches!(panel, Panel::GenerationPreview(_)) && !self.marker_generation.active() {
                self.status = i18n::tr("Edition", "GenerationDiscarded");
                self.pattern_action_preview_discarded();
            }
            if matches!(panel, Panel::GenerationPreview(_)) && self.marker_generation.active() {
                self.preview = None;
                self.panel = None;
                self.finish_marker_generation(false);
                self.status = i18n::tr("Edition", "GenerationDiscarded");
                return false;
            }
            if matches!(panel, Panel::Generation(_)) {
                self.close_generation_source();
            }
            if matches!(panel, Panel::ChartExpression(_)) && self.cancel_autogen_expression() {
                return false;
            }
            if matches!(
                panel,
                Panel::Profiles(_) | Panel::ChartExpression(_) | Panel::ConversionProfiles(_)
            ) {
                self.profile_selection = None;
                self.panel = Some(self.profile_return_panel());
                return false;
            }
            if matches!(panel, Panel::NewChart(_) | Panel::DeleteChart(_)) {
                self.status = i18n::tr("Edition", "Ready");
            }
            if matches!(panel, Panel::Timing(_)) {
                self.status = i18n::tr("Edition", "TimingDiscarded");
            }
            if matches!(panel, Panel::TimingMigration(_)) {
                self.status = i18n::tr("Edition", "LegacyTimingDiscarded");
            }
            self.deletion = None;
            self.new_chart = None;
            self.timing_migration = None;
            self.timing = None;
            self.chart_properties = None;
            self.chart_rating_input = None;
            self.song_properties = None;
            self.refresh_sample_region();
            self.marker = None;
            self.preview = None;
            self.panel = None;
            if discarded_preview {
                self.refresh();
            }
            return false;
        }
        match panel {
            Panel::ProfileWeights(_) => unreachable!("profile weights dispatched above"),
            Panel::ProfileDelete(_) => unreachable!("profile deletion dispatched above"),
            Panel::ProfileDefaults(_) => unreachable!("profile defaults dispatched above"),
            Panel::ProfileSpeed(_) => unreachable!("profile speed dispatched above"),
            Panel::NoteOwners(_) => unreachable!("note owners dispatched above"),
            Panel::Attacks(_) => unreachable!("attacks dispatched above"),
            Panel::EventSelection => unreachable!("event selection dispatched above"),
            Panel::ChartList => unreachable!("chart list dispatched above"),
            Panel::ChartEventCopy => unreachable!("chart event copy dispatched above"),
            Panel::Ftue(_)
            | Panel::Performance(_)
            | Panel::Log
            | Panel::WindowLayout(_)
            | Panel::Hotbar(_)
            | Panel::EditorHelp(_)
            | Panel::EditorAbout(_) => unreachable!("log/help dispatched above"),
            Panel::UpdateNotice(_)
            | Panel::ExternalFile(_)
            | Panel::FileMenu(_)
            | Panel::FileOpen(_)
            | Panel::FileRecent(_)
            | Panel::FileUnsaved(_)
            | Panel::FileDiscard
            | Panel::FileLoading => unreachable!("File panels dispatched above"),
            Panel::PackProperties => unreachable!("pack properties dispatched above"),
            Panel::PackSongList => unreachable!("pack song list dispatched above"),
            Panel::NoteAttributes(_) => unreachable!("note inspector dispatched above"),
            Panel::SelectionPresets(_) => unreachable!("selection presets dispatched above"),
            Panel::TimingConversion(_) => unreachable!("timing conversion dispatched above"),
            Panel::SelectedTransformReview(_) => {
                unreachable!("selected transform review dispatched above")
            }
            Panel::PatternActions(_) => unreachable!("pattern actions dispatched above"),
            Panel::QuickAdd(_) => unreachable!("quick-add dispatched above"),
            Panel::ShiftAll(_) => unreachable!("quick-add dispatched above"),
            Panel::NoteOperationReview(_) => unreachable!("note operation review dispatched above"),
            Panel::NoteConversion(_) => unreachable!("note conversion dispatched above"),
            Panel::ProfileText => unreachable!("profile name dispatched above"),
            Panel::ProfileEdit(_) => unreachable!("expression editing dispatched above"),
            Panel::DisplayTempo(_) => unreachable!("display tempo dispatched above"),
            Panel::ChartText(_) | Panel::SongText(_) => {
                unreachable!("text field input dispatched above")
            }
            Panel::NewChart(index) => self.new_chart_key(index, code),
            Panel::DeleteChart(index) => self.deletion_key(index, code),
            Panel::EmptyMenu(index) => return self.empty_menu_key(index, code),
            Panel::ConversionProfiles(index) => {
                if code == KeyCode::KeyN && !self.control && index < 2 {
                    self.create_inline_profile(
                        [ProfileKind::Performed, ProfileKind::Expressed][index],
                    );
                    return false;
                }
                if code == KeyCode::KeyE && !self.control && index < 2 {
                    self.open_profile_edit(
                        [ProfileKind::Performed, ProfileKind::Expressed][index],
                        Panel::ConversionProfiles(index),
                    );
                    return false;
                }
                if matches!(code, KeyCode::ArrowUp | KeyCode::ArrowDown) {
                    self.panel = Some(Panel::ConversionProfiles(
                        (index + if code == KeyCode::ArrowUp { 5 } else { 1 }) % 6,
                    ));
                } else if matches!(code, KeyCode::ArrowLeft | KeyCode::ArrowRight) {
                    if let Some(settings) = &mut self.profile_selection {
                        let (selected, kind) = match index {
                            0 => (&mut settings.performed, ProfileKind::Performed),
                            1 => (&mut settings.expressed, ProfileKind::Expressed),
                            _ => return false,
                        };
                        let count = settings.catalog.entries(kind).len() + 1;
                        *selected = Some(match *selected {
                            Some(current) => {
                                (current
                                    + if code == KeyCode::ArrowRight {
                                        1
                                    } else {
                                        count - 1
                                    })
                                    % count
                            }
                            None => {
                                if code == KeyCode::ArrowRight {
                                    0
                                } else {
                                    count - 1
                                }
                            }
                        });
                    }
                } else if code == KeyCode::Enter {
                    match index {
                        2 => self.stage_conversion_profiles(),
                        4..=5 => self.open_profile_edit(
                            [ProfileKind::Performed, ProfileKind::Expressed][index - 4],
                            Panel::ConversionProfiles(index - 4),
                        ),
                        3 => {
                            self.profile_selection = None;
                            self.panel = Some(self.profile_return_panel());
                        }
                        _ => {}
                    }
                }
            }
            Panel::Timing(index) => self.timing_key(index, code),
            Panel::SongProperties(index) => self.song_properties_key(index, code),
            Panel::SongSample(_) => unreachable!("sample input dispatched above"),
            Panel::WaveformColors(_) => unreachable!("waveform colours dispatched above"),
            Panel::WaveformSettings(_) => unreachable!("waveform settings dispatched above"),
            Panel::ScrollValues(_) => unreachable!("scroll values dispatched above"),
            Panel::ScrollSettings(_) => unreachable!("scroll settings dispatched above"),
            Panel::SmAuthoring(_)
            | Panel::OutputSettings(_)
            | Panel::OutputLoss(_)
            | Panel::SaveAsDestination(_)
            | Panel::SaveAsReview(_)
            | Panel::SaveAsPending(_) => unreachable!("Save As dispatched above"),
            Panel::MinimapOptions(_) | Panel::MinimapSettings(_) => {
                unreachable!("minimap settings dispatched above")
            }
            Panel::DensitySettings(_) => unreachable!("density settings dispatched above"),
            Panel::StreamSettings(_) => unreachable!("stream settings dispatched above"),
            Panel::SelectionSettings(_) => unreachable!("selection settings dispatched above"),
            Panel::SourcePreferencesImport(_) | Panel::SourcePreferencesReview(_) => {
                unreachable!("Source preferences dispatched above")
            }
            Panel::GeneralOptions(_) => unreachable!("General Options dispatched above"),
            Panel::OptionsSettings(_) => unreachable!("options dispatched above"),
            Panel::DarkSettings(_) => unreachable!("dark settings dispatched above"),
            Panel::ReceptorSettings(_) => unreachable!("receptor settings dispatched above"),
            Panel::ScrollModifierSettings(_) | Panel::KeyBindingSettings(_) => {
                unreachable!("key binding settings dispatched above")
            }
            Panel::NoteColorSettings(_) => unreachable!("note color settings dispatched above"),
            Panel::ZoomSettings(_) => unreachable!("zoom settings dispatched above"),
            Panel::AudioSettings(_) => unreachable!("audio settings dispatched above"),
            Panel::TimingMigration(index) => self.timing_migration_key(index, code),
            Panel::ChartProperties(index) => {
                if code == KeyCode::F6 {
                    self.open_chart_details(Some(Panel::ChartProperties(index)));
                    return false;
                }
                if code == KeyCode::F5 {
                    self.use_stream_description();
                    return false;
                }
                if index == 8 && self.rating_input(code) {
                    return false;
                }
                if index == 8 && matches!(code, KeyCode::ArrowLeft | KeyCode::ArrowRight) {
                    self.adjust_chart_rating(code == KeyCode::ArrowRight);
                    return false;
                }
                if matches!(code, KeyCode::ArrowUp | KeyCode::ArrowDown) {
                    let count = if self.workspace.can_normalize_stepf2_chart() {
                        12
                    } else {
                        11
                    };
                    self.panel = Some(Panel::ChartProperties(
                        (index
                            + if code == KeyCode::ArrowUp {
                                count - 1
                            } else {
                                1
                            })
                            % count,
                    ));
                } else if matches!(code, KeyCode::ArrowLeft | KeyCode::ArrowRight) {
                    if let Some(draft) = &mut self.chart_properties {
                        match index {
                            7 => {
                                let forward = code == KeyCode::ArrowRight;
                                let next = draft.difficulty().map(|d| d.step(forward)).unwrap_or(
                                    if forward {
                                        deadsync_editor::chart_identity::Difficulty::Beginner
                                    } else {
                                        deadsync_editor::chart_identity::Difficulty::Edit
                                    },
                                );
                                draft.set_difficulty(next);
                            }
                            1 => draft.set_use_chart_offset(!draft.uses_chart_offset()),
                            2 => {
                                if !draft.uses_chart_offset() {
                                    return false;
                                }
                                let delta = if self.shift { 0.001 } else { 0.0001 }
                                    * if code == KeyCode::ArrowRight {
                                        1.0
                                    } else {
                                        -1.0
                                    };
                                if let Err(error) =
                                    draft.set_music_offset(draft.music_offset() + delta)
                                {
                                    self.status = i18n::tr_fmt(
                                        "Edition",
                                        "Error",
                                        &[("message", &crate::i18n::editor_error(&error))],
                                    );
                                }
                            }
                            _ => {}
                        }
                    }
                } else if code == KeyCode::Enter {
                    match index {
                        0 => self.open_chart_expression(),
                        4 => self.apply_chart_properties(),
                        6 => self.open_timing(),
                        9 => self.open_chart_text(),
                        10 => self.open_display_tempo(),
                        11 => self.normalize_stepf2_chart(),
                        8 => {
                            if self.stage_chart_rating() {
                                self.status = i18n::tr("Edition", "ChartRatingStaged");
                            }
                        }
                        5 => {
                            self.chart_properties = None;
                            self.chart_rating_input = None;
                            self.panel = None;
                        }
                        _ => {}
                    }
                }
            }
            Panel::ChartExpression(index) => {
                if index == 0 && code == KeyCode::KeyN && !self.control {
                    self.create_inline_profile(ProfileKind::Expressed);
                    return false;
                }
                if index == 0 && code == KeyCode::KeyE && !self.control {
                    self.open_profile_edit(ProfileKind::Expressed, Panel::ChartExpression(0));
                    return false;
                }
                if matches!(code, KeyCode::ArrowUp | KeyCode::ArrowDown) {
                    self.panel = Some(Panel::ChartExpression(
                        (index + if code == KeyCode::ArrowUp { 3 } else { 1 }) % 4,
                    ));
                } else if index == 0 && matches!(code, KeyCode::ArrowLeft | KeyCode::ArrowRight) {
                    if let Some(settings) = &mut self.profile_selection {
                        let count = settings.catalog.entries(ProfileKind::Expressed).len();
                        if count > 0 {
                            settings.expressed = Some(match settings.expressed {
                                Some(current) => {
                                    (current
                                        + if code == KeyCode::ArrowRight {
                                            1
                                        } else {
                                            count - 1
                                        })
                                        % count
                                }
                                None => {
                                    if code == KeyCode::ArrowRight {
                                        0
                                    } else {
                                        count - 1
                                    }
                                }
                            });
                        }
                    }
                } else if code == KeyCode::Enter {
                    match index {
                        1 => self.stage_chart_expression(),
                        3 => self
                            .open_profile_edit(ProfileKind::Expressed, Panel::ChartExpression(0)),
                        2 => {
                            if !self.cancel_autogen_expression() {
                                self.profile_selection = None;
                                self.panel = Some(Panel::ChartProperties(0));
                            }
                        }
                        _ => {}
                    }
                }
            }
            Panel::Profiles(index) => {
                if code == KeyCode::KeyN && !self.control && index < 3 {
                    self.create_inline_profile(
                        [
                            ProfileKind::Pattern,
                            ProfileKind::Performed,
                            ProfileKind::Expressed,
                        ][index],
                    );
                    return false;
                }
                if code == KeyCode::KeyE && !self.control && index < 3 {
                    self.open_profile_edit(
                        [
                            ProfileKind::Pattern,
                            ProfileKind::Performed,
                            ProfileKind::Expressed,
                        ][index],
                        Panel::Profiles(index),
                    );
                    return false;
                }
                if matches!(code, KeyCode::ArrowUp | KeyCode::ArrowDown) {
                    self.panel = Some(Panel::Profiles(
                        (index + if code == KeyCode::ArrowUp { 7 } else { 1 }) % 8,
                    ));
                } else if matches!(code, KeyCode::ArrowLeft | KeyCode::ArrowRight) {
                    if let Some(settings) = &mut self.profile_selection {
                        let (selected, kind) = match index {
                            0 => (&mut settings.pattern, ProfileKind::Pattern),
                            1 => (&mut settings.performed, ProfileKind::Performed),
                            2 => (&mut settings.expressed, ProfileKind::Expressed),
                            _ => return false,
                        };
                        let count = settings.catalog.entries(kind).len();
                        if count > 0 {
                            *selected = Some(match *selected {
                                Some(current) => {
                                    (current
                                        + if code == KeyCode::ArrowRight {
                                            1
                                        } else {
                                            count - 1
                                        })
                                        % count
                                }
                                None => {
                                    if code == KeyCode::ArrowRight {
                                        0
                                    } else {
                                        count - 1
                                    }
                                }
                            });
                        }
                    }
                } else if code == KeyCode::Enter {
                    match index {
                        3 if matches!(self.catalog_target, ProfileTarget::Application) => {
                            self.profile_selection = None;
                            self.panel = Some(self.profile_return_panel());
                        }
                        3 => self.stage_marker_profiles(),
                        5..=7 => self.open_profile_edit(
                            [
                                ProfileKind::Pattern,
                                ProfileKind::Performed,
                                ProfileKind::Expressed,
                            ][index - 5],
                            Panel::Profiles(index - 5),
                        ),
                        4 => {
                            self.profile_selection = None;
                            self.panel = Some(
                                if matches!(self.catalog_target, ProfileTarget::Application) {
                                    self.profile_return_panel()
                                } else {
                                    Panel::Marker(12)
                                },
                            );
                        }
                        _ => {}
                    }
                }
            }
            Panel::ConfirmMarkerDelete => {
                if code == KeyCode::Enter {
                    self.commit_marker(true);
                }
            }
            Panel::Marker(index) => {
                if matches!(code, KeyCode::ArrowUp | KeyCode::ArrowDown) {
                    self.panel = Some(Panel::Marker(
                        (index + if code == KeyCode::ArrowUp { 15 } else { 1 }) % 16,
                    ));
                } else if matches!(code, KeyCode::ArrowLeft | KeyCode::ArrowRight) {
                    if let Some(draft) = &mut self.marker {
                        let forward = code == KeyCode::ArrowRight;
                        let spacing =
                            deadsync_editor::workspace::snap_edit_rows(self.workspace.snap());
                        let adjust = |value: u64| {
                            if forward {
                                value.saturating_add(spacing).min(i32::MAX as u64)
                            } else {
                                value.saturating_sub(spacing)
                            }
                        };
                        match index {
                            0 => draft.start = adjust(draft.start),
                            1 => draft.definition.length = adjust(draft.definition.length),
                            2 => {
                                draft.definition.random_seed = draft
                                    .definition
                                    .random_seed
                                    .wrapping_add(if forward { 1 } else { -1 })
                            }
                            3 => {
                                draft.definition.start_position_inclusive =
                                    !draft.definition.start_position_inclusive
                            }
                            4 => {
                                draft.definition.end_position_inclusive =
                                    !draft.definition.end_position_inclusive
                            }
                            5 => {
                                draft.definition.ignore_preceding_distribution =
                                    !draft.definition.ignore_preceding_distribution
                            }
                            _ => {}
                        }
                    }
                } else if code == KeyCode::Enter {
                    match index {
                        6 => self.commit_marker(false),
                        7 => self.panel = Some(Panel::ConfirmMarkerDelete),
                        8 => {
                            self.marker = None;
                            self.panel = None;
                        }
                        9 => self.clear_marker_notes(),
                        10 => self.navigate_marker(false),
                        11 => self.navigate_marker(true),
                        12 => self.open_marker_profiles(),
                        13 => self.generate_inspected_marker(),
                        14 => self.new_inspected_marker_seed(false),
                        15 => self.new_inspected_marker_seed(true),
                        _ => {}
                    }
                }
            }
            Panel::Pattern(index) => {
                if matches!(code, KeyCode::ArrowUp | KeyCode::ArrowDown) {
                    self.panel = Some(Panel::Pattern(
                        (index + if code == KeyCode::ArrowUp { 8 } else { 1 }) % 9,
                    ));
                } else if matches!(code, KeyCode::ArrowLeft | KeyCode::ArrowRight) {
                    let forward = code == KeyCode::ArrowRight;
                    match index {
                        1 => {
                            self.pattern.subdivision =
                                (self.pattern.subdivision + if forward { 1 } else { 8 }) % 9
                        }
                        2 => {
                            self.pattern.preset =
                                (self.pattern.preset + if forward { 1 } else { 3 }) % 4
                        }
                        3 => {
                            self.pattern.seed =
                                self.pattern.seed.wrapping_add(if forward { 1 } else { -1 })
                        }
                        4 => self.pattern.span.include_start = !self.pattern.span.include_start,
                        5 => self.pattern.span.include_end = !self.pattern.span.include_end,
                        6 => self.pattern.ignore_distribution = !self.pattern.ignore_distribution,
                        _ => {}
                    }
                } else if code == KeyCode::Enter {
                    match index {
                        7 => self.start_pattern(),
                        8 => self.panel = None,
                        _ => {}
                    }
                }
            }
            Panel::Batch(index) => self.batch_key(index, code),
            Panel::PatternSet(index) => self.pattern_set_key(index, code),
            Panel::Regeneration(index) => {
                if matches!(code, KeyCode::ArrowUp | KeyCode::ArrowDown) {
                    self.panel = Some(Panel::Regeneration(
                        (index + if code == KeyCode::ArrowUp { 2 } else { 1 }) % 3,
                    ));
                } else if code == KeyCode::Enter {
                    self.panel = None;
                    match index {
                        0 => self.regenerate_saved_pattern(),
                        1 => self.open_pattern_set(),
                        _ => {}
                    }
                }
            }
            Panel::Generation(index) => {
                if matches!(code, KeyCode::ArrowUp | KeyCode::ArrowDown) {
                    self.panel = Some(Panel::Generation(
                        (index + if code == KeyCode::ArrowUp { 7 } else { 1 }) % 8,
                    ));
                } else if matches!(code, KeyCode::ArrowLeft | KeyCode::ArrowRight) {
                    let forward = code == KeyCode::ArrowRight;
                    self.adjust_generation_setting(index, forward);
                } else if code == KeyCode::Enter {
                    match index {
                        3 => self.start_generation(),
                        4 => {
                            self.close_generation_source();
                            self.panel = None;
                        }
                        5 => self.open_conversion_profiles(),
                        6 => self.open_autogen_source_expression(Panel::Generation(6)),
                        _ => {}
                    }
                }
            }
            Panel::GenerationPreview(index) => {
                let all_failed = matches!(&self.preview, Some(GenerationPreview::Batch {preview, ..}) if preview.report().generated == 0);
                if matches!(code, KeyCode::ArrowLeft | KeyCode::ArrowRight) {
                    self.change_batch_entry(code == KeyCode::ArrowRight);
                    self.change_pattern_set_entry(code == KeyCode::ArrowRight);
                } else if matches!(code, KeyCode::ArrowUp | KeyCode::ArrowDown) {
                    self.panel = Some(Panel::GenerationPreview(if all_failed {
                        0
                    } else {
                        1 - index
                    }));
                } else if code == KeyCode::Enter {
                    if index == 1 || all_failed {
                        self.preview = None;
                        self.panel = None;
                        self.status = i18n::tr("Edition", "GenerationDiscarded");
                        self.pattern_action_preview_discarded();
                        self.finish_marker_generation(false);
                        self.refresh();
                    } else if let Some(preview) = &self.preview {
                        let pattern = matches!(preview, GenerationPreview::Pattern(_));
                        let clearing = matches!(preview, GenerationPreview::Clear(_));
                        let pattern_set = matches!(preview, GenerationPreview::PatternSet { .. });
                        let no_changes = matches!(preview,GenerationPreview::PatternSet{preview,..} if !preview.has_changes());
                        let batch = matches!(preview, GenerationPreview::Batch { .. });
                        let note_presentation = if pattern || clearing || pattern_set {
                            match self.capture_song_property_presentation() {
                                Ok(before) => Some(before),
                                Err(error) => {
                                    self.status = i18n::editor_error(&error).into();
                                    return false;
                                }
                            }
                        } else {
                            None
                        };
                        let generated_chart_focus = if matches!(
                            preview,
                            GenerationPreview::Chart(_) | GenerationPreview::Batch { .. }
                        ) {
                            match self.chart_focus_time() {
                                Ok(time) => Some((time, self.paused_playback.is_some())),
                                Err(error) => {
                                    self.status = i18n::editor_error(&error).into();
                                    return false;
                                }
                            }
                        } else {
                            None
                        };
                        let mut note_application = None;
                        let result = match preview {
                            GenerationPreview::Chart(p) => {
                                self.workspace.apply_generated(p).map(|_| ())
                            }
                            GenerationPreview::Batch { preview, .. } => {
                                self.workspace.apply_batch_generated(preview).map(|_| ())
                            }
                            GenerationPreview::Pattern(p) => {
                                if note_presentation.is_some() {
                                    self.workspace
                                        .apply_generated_pattern_with_presentation_receipt(p)
                                        .map(|application| {
                                            note_application = Some(application);
                                        })
                                } else {
                                    self.workspace.apply_generated_pattern(p).map(|_| ())
                                }
                            }
                            GenerationPreview::Clear(p) => self
                                .workspace
                                .apply_cleared_pattern_with_presentation_receipt(p)
                                .map(|application| {
                                    note_application = Some(application);
                                }),
                            GenerationPreview::PatternSet { preview, .. } => self
                                .workspace
                                .apply_pattern_set_with_presentation_receipt(preview)
                                .map(|application| {
                                    note_application = Some(application);
                                }),
                        };
                        match result {
                            Ok(_) => {
                                self.pattern_action_preview_applied();
                                self.preview = None;
                                self.panel = None;
                                self.status = i18n::tr(
                                    "Edition",
                                    if pattern_set {
                                        if no_changes {
                                            "PatternSetNoChanges"
                                        } else {
                                            "PatternSetApplied"
                                        }
                                    } else if batch {
                                        "BatchApplied"
                                    } else if clearing {
                                        "MarkerCleared"
                                    } else if pattern {
                                        "PatternApplied"
                                    } else {
                                        "GenerationApplied"
                                    },
                                );
                                if let (Some(before), Some(application)) =
                                    (note_presentation, note_application)
                                {
                                    if let Some(receipt) = application.presentation_receipt() {
                                        if let Err(error) =
                                            self.rebind_song_property_presentation(before, receipt)
                                        {
                                            self.status = i18n::editor_error(&error).into();
                                        }
                                    }
                                }
                                if let Some((time, paused)) = generated_chart_focus {
                                    let focused = (|| -> Result<(), deadsync_editor::Error> {
                                        let chart = self.workspace.chart();
                                        let position =
                                            deadsync_editor::chart_focus::Position::at_time(
                                                &self.workspace.file().session,
                                                chart,
                                                time,
                                            )?;
                                        let audio = self.prepare_chart_focus_audio(chart);
                                        self.workspace
                                            .seek_preserving_selection(position.edit_row())?;
                                        self.clear_unfocused_chart_selection();
                                        self.apply_chart_focus_audio(audio, paused, &position);
                                        self.focus_position = Some(position);
                                        Ok(())
                                    })();
                                    if let Err(error) = focused {
                                        self.status = i18n::editor_error(&error).into();
                                    }
                                }
                                self.refresh();
                                // Rebind the inspector after refresh has consumed
                                // the content revision and presentation callbacks.
                                self.finish_marker_generation(true);
                            }
                            Err(error) => {
                                self.status = i18n::tr_fmt(
                                    "Edition",
                                    "Error",
                                    &[("message", &crate::i18n::editor_error(&error))],
                                )
                            }
                        }
                    }
                }
            }
            Panel::Menu(index) | Panel::Transforms(index) | Panel::Unsaved(index) => {
                let count = match panel {
                    Panel::Menu(_) => 36,
                    Panel::Transforms(_) => 12,
                    _ => 3,
                };
                if matches!(code, KeyCode::ArrowUp | KeyCode::ArrowDown) {
                    let next = (index
                        + if code == KeyCode::ArrowUp {
                            count - 1
                        } else {
                            1
                        })
                        % count;
                    self.panel = Some(match panel {
                        Panel::Menu(_) => Panel::Menu(next),
                        Panel::Transforms(_) => Panel::Transforms(next),
                        _ => Panel::Unsaved(next),
                    });
                } else if code == KeyCode::Enter {
                    self.panel = None;
                    if matches!(panel, Panel::Transforms(_)) {
                        if index == 11 {
                            self.open_note_attributes();
                            return false;
                        }
                        if index == 10 {
                            self.command_open_note_owners();
                            return false;
                        }
                        if index == 9 {
                            self.command_open_note_conversion();
                            return false;
                        }
                        use deadsync_editor::transform::Transform;
                        let transform = match index {
                            0 => Transform::Mirror,
                            1 => Transform::Flip,
                            2 => Transform::ShiftRows(
                                -(deadsync_editor::workspace::snap_shift_rows(self.workspace.snap())
                                    as i64),
                            ),
                            3 => Transform::ShiftRows(deadsync_editor::workspace::snap_shift_rows(
                                self.workspace.snap(),
                            ) as i64),
                            4..=7 => Transform::ShiftLanes {
                                right: index % 2 == 1,
                                wrap: index >= 6,
                            },
                            8 => Transform::MirrorAndFlip,
                            _ => unreachable!("bounded transform menu"),
                        };
                        self.command(Command::Transform(transform));
                    } else if matches!(panel, Panel::Unsaved(_)) {
                        match index {
                            1 => {
                                self.command(Command::Save);
                                return !self.workspace.file().session.is_dirty();
                            }
                            2 => self.panel = Some(Panel::ConfirmDiscard),
                            _ => {}
                        }
                    } else {
                        match index {
                            1 => self.command(Command::Save),
                            2 => self.command(Command::Undo),
                            3 => self.command(Command::Redo),
                            4 => self.panel = Some(Panel::Transforms(0)),
                            5 => {
                                self.open_generation();
                            }
                            6 => self.open_pattern(),
                            7 => self.panel = Some(Panel::Regeneration(0)),
                            8 => self.open_marker(),
                            9 => self.open_chart_properties(),
                            10 => self.open_batch(),
                            11 => self.command(Command::SaveRecovery),
                            12 => {
                                self.help = true;
                                self.help_page = 0;
                            }
                            13 => return self.request_close(),
                            14 => self.open_analysis(),
                            15 => self.command(Command::DuplicateChart),
                            16 => self.open_chart_list(),
                            17 => self.open_chart_event_copy(),
                            18 => self.open_pack_properties(),
                            19 => self.open_pack_song_list(),
                            20 => self.open_receptor_settings(),
                            21 => self.open_note_color_settings(),
                            22 => self.open_save_as(),
                            23 => self.open_key_binding_settings(),
                            24 => self.open_output_settings(),
                            25 => self.open_file_menu(),
                            26 => self.open_density_settings(),
                            27 => self.open_dark_settings(),
                            28 => self.open_stream_settings(),
                            29 => self.open_display_options(),
                            30 => self.open_general_options(),
                            31 => self.open_log(),
                            32 => self.open_editor_help(),
                            33 => self.open_performance(),
                            34 => self.open_profile_manager(),
                            35 => self.open_assistant(),
                            _ => {}
                        }
                    }
                }
            }
            Panel::ConfirmDiscard if code == KeyCode::Enter => return true,
            _ => {}
        }
        false
    }

    /// Whether an immutable recovery snapshot is still being written.
    pub fn recovery_pending(&self) -> bool {
        self.auto_recovery.is_pending()
    }

    /// Request a background draft without waiting for disk I/O.
    pub fn autosave(&mut self) {
        if !self.has_song() {
            return;
        }
        if self.save_as_modal() {
            self.status = i18n::tr("Edition", "SaveAsBusy");
            return;
        }
        if let Err(error) = self
            .auto_recovery
            .request(self.workspace.file(), std::time::Instant::now())
        {
            self.recovery_error(error);
        }
    }

    fn recovery_error(&mut self, error: deadsync_editor::Error) {
        self.status = if matches!(error, deadsync_editor::Error::RecoveryConflict) {
            i18n::tr("Edition", "RecoveryExists")
        } else {
            i18n::tr_fmt(
                "Edition",
                "Error",
                &[("message", &crate::i18n::editor_error(&error))],
            )
        };
    }

    pub fn actors(&self, actors: &mut Vec<Actor>) {
        if self.entry_menu.is_some() {
            self.entry_menu_actors(actors);
            if let Some(panel) = self.panel { self.panel_actors(panel, actors); }
            return;
        }
        if self.assistant.open {
            self.assistant_actors(actors);
            return;
        }
        self.begin_waveform_frame();
        self.preferences_durability_actors(actors);
        let width = screen_width();
        let height = screen_height();
        self.song_background_actors(actors);
        self.dark_background_actors(
            actors,
            deadsync_editor::dark_preferences::Order::AfterBackground,
        );
        text(
            actors,
            &i18n::tr("Edition", "Title"),
            18.0,
            15.0,
            0.85,
            [0.45, 0.85, 1.0, 1.0],
        );
        text(actors, &self.toolbar, 18.0, 45.0, 0.62, [1.0; 4]);
        text(
            actors,
            &self.chart_label,
            18.0,
            70.0,
            0.55,
            [0.65, 0.7, 0.8, 1.0],
        );
        self.chart_views_actors(actors);
        let shortcuts = i18n::tr_fmt(
            "Edition",
            if self.workspace.has_chart() {
                "Shortcuts"
            } else {
                "NoChartShortcuts"
            },
            &[(
                "close",
                &self.command_binding_label(
                    deadsync_editor::key_binding_preferences::Action::CloseEditor,
                ),
            )],
        );
        let shortcut_width = (width - 36.0).max(1.0);
        actors.push(act!(text: font("miso"): settext(shortcuts): align(0.0,0.0): xy(18.0,height-70.0): zoom(0.5): wrapwidthpixels(shortcut_width/0.5): maxwidth(shortcut_width): maxheight(20.0): diffuse(0.65,0.7,0.8,1.0): z(8006)));
        // Reserve a bounded multiline footer for localized help and errors.
        let status_width = (width - 36.0).max(1.0);
        actors.push(act!(text: font("miso"): settext(self.status.clone()): align(0.0,0.0): xy(18.0,height-50.0): zoom(0.5): wrapwidthpixels(status_width/0.5): maxwidth(status_width): maxheight(42.0): diffuse(0.9,0.9,0.9,1.0): z(8006)));
        if self.help && self.preview.is_none() && self.panel.is_none() {
            self.dark_background_actors(
                actors,
                deadsync_editor::dark_preferences::Order::AfterWaveForm,
            );
            self.help_actors(actors);
            return;
        }
        if !self.workspace.has_chart() {
            self.dark_background_actors(
                actors,
                deadsync_editor::dark_preferences::Order::AfterWaveForm,
            );
            self.no_chart_actors(actors);
            return;
        }
        self.inactive_view_actors(actors);
        let grid = self
            .preview
            .as_ref()
            .map(GenerationPreview::grid)
            .unwrap_or_else(|| self.workspace.grid());
        let preview_data = self.preview_source_chart().and_then(|source| {
            self.view_inputs
                .get(&self.workspace.file().session, source)
                .ok()
        });
        let display_signatures =
            preview_data.map_or(self.signatures.as_ref(), |data| data.signatures.as_ref());
        let display_labels = preview_data.map_or(self.labels.as_ref(), |data| data.labels.as_ref());
        let display_regions = preview_data.map_or(&self.region_index, |data| &data.regions);
        let side_panel = self.pattern_set_side_panel();
        let field_center = self.receptor_canvas_position().0;
        let available_width = if side_panel {
            width - 570.0
        } else {
            width - 210.0
        };
        let lane_width = (available_width.max(80.0) / f32::from(grid.columns())).min(48.0);
        let field_width = lane_width * f32::from(grid.columns());
        let left = field_center - field_width * 0.5;
        let top = 105.0;
        let bottom = (height - 85.0).max(top);
        let cursor_y = self.chart_viewport().cursor;
        let projection = match self.display_projection(top, bottom, cursor_y) {
            Ok(projection) => projection,
            Err(error) => {
                text(
                    actors,
                    &i18n::tr_fmt(
                        "Edition",
                        "Error",
                        &[("message", &crate::i18n::editor_error(&error))],
                    ),
                    18.0,
                    top,
                    0.6,
                    [1.0, 0.5, 0.5, 1.0],
                );
                if let Some(panel) = self.panel {
                    self.panel_actors(panel, actors);
                }
                return;
            }
        };
        let label_end = display_labels
            .and_then(|labels| labels.values().last_key_value().map(|(&row, _)| row))
            .unwrap_or(0);
        let last_row = grid
            .last_row()
            .max(self.workspace.row().saturating_add(48 * 16))
            .max(display_regions.last_row())
            .max(label_end)
            .max(self.attack_last_row());
        let ranges = match projection.visible_ranges(top, bottom, last_row) {
            Ok(ranges) => ranges,
            Err(error) => {
                text(
                    actors,
                    &i18n::tr_fmt(
                        "Edition",
                        "Error",
                        &[("message", &crate::i18n::editor_error(&error))],
                    ),
                    18.0,
                    top,
                    0.6,
                    [1.0, 0.5, 0.5, 1.0],
                );
                if let Some(panel) = self.panel {
                    self.panel_actors(panel, actors);
                }
                return;
            }
        };
        let geometry = view_layout::Geometry {
            source: self.workspace.chart(),
            order: 0,
            focused: true,
            left,
            field_width,
            lane_width,
            clip_left: 0.0,
            clip_right: if side_panel { width - 390.0 } else { width },
        };
        let viewport = view_render::Viewport {
            top,
            bottom,
            cursor: cursor_y,
        };
        self.source_density_actors(actors, geometry, viewport);
        let waveform_started = std::time::Instant::now();
        self.waveform_all_view_actors(actors, top, bottom, &projection);
        self.record_performance_stage(
            deadsync_editor::performance::monitor::Timing::Waveform,
            waveform_started.elapsed(),
        );
        let chart_events_started = std::time::Instant::now();
        self.dark_background_actors(
            actors,
            deadsync_editor::dark_preferences::Order::AfterWaveForm,
        );
        self.sample_region_actors(actors, field_center, field_width, top, bottom, &projection);
        self.attack_actors(actors, left, top, bottom, &projection, &ranges);
        self.receptor_actors(actors, geometry, viewport);
        for lane in 0..=grid.columns() {
            actors.push(act!(quad: xy(left + f32::from(lane) * lane_width, (top + bottom) * 0.5): zoomto(1.0, bottom - top): diffuse(0.12, 0.16, 0.22, 1.0): z(8001)));
        }
        let overview_bins = ((bottom - top).ceil() as usize)
            .saturating_add(2)
            .clamp(1, 4096);
        let range_budget = (overview_bins / ranges.len().max(1)).max(1);
        let render = self.render_policy();
        let mut marker_count = 0usize;
        let marker_limit = self.selection_marker_budget(self.workspace.chart());
        for &(start, end) in ranges.iter().take(overview_bins) {
            let bands = deadsync_editor::projection::RowBands::new(start, end, range_budget)
                .expect("ordered viewport bounds and bounded overview bins");
            for (a, b) in bands {
                // Query one representative boundary per pixel band. At detailed
                // scales each band contains at most two integer rows.
                if render.markers && marker_count < marker_limit {
                    if let Some(beat_row) = a.div_ceil(48).checked_mul(48).filter(|r| *r <= b) {
                        let is_measure = display_signatures.is_some_and(|signatures| {
                            signatures
                                .measure_position(beat_row)
                                .is_ok_and(|position| position.row_in_measure == 0)
                        });
                        if !is_measure {
                            if let Some(y) = projection
                                .y(beat_row)
                                .filter(|y| *y >= f64::from(top) && *y <= f64::from(bottom))
                            {
                                let y = y as f32;
                                actors.push(act!(quad: xy(field_center,y): zoomto(field_width,1.0): diffuse(0.6,0.7,0.8,0.15): z(8001)));
                                marker_count += 1;
                            }
                        }
                    }
                    if let Some(signatures) = display_signatures {
                        if marker_count >= marker_limit {
                            continue;
                        }
                        if a <= i32::MAX as u64 {
                            if let Ok(mut starts) =
                                signatures.measure_starts(a, b.min(i32::MAX as u64))
                            {
                                if let Some((measure_row, measure)) = starts.next() {
                                    if let Some(y) = projection
                                        .y(measure_row)
                                        .filter(|y| *y >= f64::from(top) && *y <= f64::from(bottom))
                                    {
                                        let y = y as f32;
                                        actors.push(act!(quad: xy(field_center,y): zoomto(field_width,1.0): diffuse(0.6,0.7,0.8,0.4): z(8001)));
                                        marker_count += 1;
                                        text(
                                            actors,
                                            &(measure + 1).to_string(),
                                            left - 30.0,
                                            y,
                                            0.45,
                                            [0.6, 0.7, 0.8, 1.0],
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut shown_regions = std::collections::BTreeSet::new();
        for &(start, end) in ranges.iter().take(overview_bins) {
            for (a, b) in display_regions
                .visible(start, end, range_budget)
                .expect("ordered viewport bounds and bounded region budget")
            {
                if !shown_regions.insert((a, b)) {
                    continue;
                }
                let (Some(y1), Some(y2)) = (
                    projection.clipped_y(a, top, bottom),
                    projection.clipped_y(b, top, bottom),
                ) else {
                    continue;
                };
                let (y1, y2) = (y1 as f32, y2 as f32);
                if render.regions {
                    actors.push(act!(quad: xy(left-9.0,(y1+y2)*0.5): zoomto(4.0,(y2-y1).abs().max(2.0)): diffuse(0.7,0.4,1.0,0.8): z(8002)));
                }
            }
        }
        let selection = match &self.preview {
            Some(GenerationPreview::Pattern(p)) => Some((p.generated().start, p.generated().end)),
            Some(GenerationPreview::PatternSet { preview, entry }) => {
                preview.entries().get(*entry).and_then(|entry| {
                    self.saved_regions
                        .iter()
                        .find(|(row, _)| *row == entry.row)
                        .copied()
                })
            }
            _ => {
                if self.preview.is_none() {
                    self.workspace.selection()
                } else {
                    None
                }
            }
        };
        if let Some((a, b)) = selection {
            if let (Some(y1), Some(y2)) = (
                projection.clipped_y(a, top, bottom),
                projection.clipped_y(b, top, bottom),
            ) {
                let (y1, y2) = (y1 as f32, y2 as f32);
                actors.push(act!(quad: xy(field_center, (y1 + y2) * 0.5): zoomto(field_width, (y2 - y1).abs().max(2.0)): diffuse(0.2, 0.6, 0.9, 0.2): z(8002)));
            }
        }
        let layout = self
            .preview
            .as_ref()
            .map(GenerationPreview::layout)
            .unwrap_or_else(|| {
                &self.workspace.file().session.document().charts()[self.workspace.chart()]
                    .steps_type
            });
        let indicator_layout = layout;
        let players = &self.note_color_preferences().colors.players;
        if let Some(rgb) = players.get(self.workspace.player() as usize % players.len()) {
            if let Ok(mut indicator) = player_indicator::actors(
                indicator_layout,
                true,
                geometry.right(),
                viewport.cursor,
                geometry.lane_width * self.zoom.size_zoom() as f32 / 128.0,
                *rgb,
            ) {
                for actor in &mut indicator {
                    let _ = hold_render::clip_world_sprite(
                        actor,
                        [
                            geometry.clip_left,
                            viewport.top,
                            geometry.clip_right,
                            viewport.bottom,
                        ],
                    );
                }
                actors.extend(
                    indicator
                        .into_iter()
                        .filter(|a| matches!(a, Actor::Sprite { visible: true, .. })),
                );
            }
        }
        let policy = self.receptor_policy(geometry.source);
        let padding = lane_width * self.zoom.size_zoom() as f32;
        let note_ranges = projection
            .visible_ranges(top - padding, bottom + padding, last_row)
            .unwrap_or_else(|_| ranges.clone());
        let source_plan = self.source_viewport_plan(geometry, viewport);
        if let Ok(plan) = &source_plan {
            self.misc_event_actors_from_plan(actors, geometry, viewport, plan);
        } else if let Err(error) = &source_plan {
            text(
                actors,
                &i18n::tr_fmt(
                    "Edition",
                    "Error",
                    &[("message", &crate::i18n::editor_error(error))],
                ),
                geometry.left,
                viewport.bottom - 48.0,
                0.35,
                [1.0, 0.5, 0.3, 1.0],
            );
        }
        if render.notes {
            let mut stats = view_render::NoteRenderStats::default();
            if let Ok(plan) = &source_plan {
                // Preserve original admitted identities and their order. An
                // edited head and a committed head may share one Position.
                for group in plan.admission.heads().chunk_by(|a, b| a.edited == b.edited) {
                    if group[0].edited {
                        let drafts = group
                            .iter()
                            .filter_map(deadsync_editor::lane_entry::Head::draft)
                            .collect::<Vec<_>>();
                        stats.partial |= self.lane_entry_actors(
                            actors,
                            &projection,
                            geometry,
                            viewport,
                            &drafts,
                        );
                    } else {
                        let positions = group.iter().map(|h| h.position).collect::<Vec<_>>();
                        let part = view_render::notes(
                            actors,
                            grid,
                            layout,
                            &projection,
                            geometry,
                            viewport,
                            &note_ranges,
                            self.zoom.size_zoom() as f32,
                            positions.len(),
                            policy.as_ref(),
                            self.reverse_display,
                            selection,
                            Some((&self.hold_colors, display_signatures)),
                            None,
                            Some(&positions),
                            self.selected_note_positions_for_render(geometry.source)
                                .as_ref(),
                        );
                        stats.partial |= part.partial;
                        stats.candidates += part.candidates;
                        stats.tree_queries += part.tree_queries;
                    }
                }
                stats.partial |= plan.admission.stopped_by_quota;
            }
            view_render::partial_notice(actors, geometry, viewport, stats);
        }
        view_render::cursor(actors, geometry, viewport);
        self.region_selection_overlay(actors, geometry, viewport, source_plan.as_ref().ok());
        self.record_performance_stage(
            deadsync_editor::performance::monitor::Timing::ChartEvents,
            chart_events_started.elapsed(),
        );
        let minimap_started = std::time::Instant::now();
        self.minimap_actors(actors);
        self.record_performance_stage(
            deadsync_editor::performance::monitor::Timing::MiniMap,
            minimap_started.elapsed(),
        );
        if let Some(panel) = self.panel {
            self.panel_actors(panel, actors);
        }
    }

    /// The overlay owns generated notes, but its timing comes from the chart
    /// actually used by that worker, not the focused destination placeholder.
    pub(super) fn preview_source_chart(&self) -> Option<usize> {
        self.preview.as_ref().map(|preview| match preview {
            GenerationPreview::Chart(p) => p.source_chart(),
            GenerationPreview::Batch { preview, entry } => preview.entries()[*entry].source_chart,
            _ => self.workspace.chart(),
        })
    }
    pub(super) fn preview_position(
        &self,
    ) -> Result<Option<deadsync_editor::chart_focus::Position>, deadsync_editor::Error> {
        let Some(source) = self.preview_source_chart() else {
            return Ok(None);
        };
        let session = &self.workspace.file().session;
        if let Some(position) = self
            .receptor_views
            .preview_navigation()
            .filter(|position| position.is_bound_to(session, source))
        {
            let time = self.chart_focus_time()?;
            return if time.to_bits() == position.music_time().to_bits() {
                Ok(Some(position.clone()))
            } else {
                deadsync_editor::chart_focus::Position::at_time(session, source, time).map(Some)
            };
        }
        if self.chart_transport_is_playing() {
            let time = self.chart_focus_time()?;
            return deadsync_editor::chart_focus::Position::at_time(session, source, time)
                .map(Some);
        }
        let row = self.capture_song_property_presentation()?.row();
        deadsync_editor::chart_focus::Position::at_fractional_row(session, source, row).map(Some)
    }
    fn row_projection(
        &self,
        top: f32,
        bottom: f32,
        cursor_y: f32,
    ) -> deadsync_editor::projection::RowProjection {
        deadsync_editor::projection::RowProjection::new(
            self.workspace.row(),
            f64::from(cursor_y),
            self.zoom
                .spacing(deadsync_editor::zoom::SpacingMode::ConstantRow)
                * self.zoom.spacing_zoom(),
            f64::from(top),
            f64::from(bottom),
        )
        .expect("finite editor viewport with cursor inside bounds")
        .with_reverse(self.reverse_display)
        .with_row_offset(
            self.preview_position()
                .ok()
                .flatten()
                .map(|position| position.row())
                .or_else(|| self.playback_position().map(|(_, row)| row))
                .map_or(0.0, |row| row - self.workspace.row() as f64),
        )
        .expect("finite mapped playback row")
    }

    fn panel_actors_unscaled(&self, panel: Panel, actors: &mut Vec<Actor>) {
        if let Panel::Ftue(index) = panel {
            self.ftue_actors(actors, index);
            return;
        }
        if let Panel::Performance(index) = panel {
            self.performance_actors(index, actors);
            return;
        }
        if matches!(panel, Panel::Log) {
            self.log_actors(actors);
            return;
        }
        if let Panel::SmAuthoring(index) = panel {
            self.sm_authoring_actors(actors, index);
            return;
        }
        if let Panel::WindowLayout(index) = panel {
            self.window_layout_actors(actors, index);
            return;
        }
        if let Panel::EditorHelp(index) = panel {
            self.editor_help_actors(actors, index);
            return;
        }
        if let Panel::Hotbar(index) = panel {
            self.hotbar_actors(actors, index);
            return;
        }
        if let Panel::EditorAbout(view) = panel {
            self.editor_about_actors(actors, view);
            return;
        }
        if let Panel::UpdateNotice(index) = panel {
            self.update_notice_actors(index, actors);
            return;
        }
        if let Panel::ExternalFile(index) = panel {
            self.external_file_actors(index, actors);
            return;
        }
        if let Panel::FileMenu(index)
        | Panel::FileOpen(index)
        | Panel::FileRecent(index)
        | Panel::FileUnsaved(index) = panel
        {
            self.file_menu_actors(index, actors);
            return;
        }
        if matches!(panel, Panel::FileDiscard | Panel::FileLoading) {
            self.file_menu_actors(0, actors);
            return;
        }
        if let Panel::OutputSettings(index) | Panel::OutputLoss(index) = panel {
            self.output_actors(index, actors);
            return;
        }
        if let Panel::SaveAsDestination(index)
        | Panel::SaveAsReview(index)
        | Panel::SaveAsPending(index) = panel
        {
            self.save_as_actors(index, actors);
            return;
        }
        if matches!(panel, Panel::PackSongList) {
            self.pack_song_list_actors(actors);
            return;
        }
        if matches!(panel, Panel::PackProperties) {
            self.pack_properties_actors(actors);
            return;
        }
        if let Panel::NoteColorSettings(index) = panel {
            self.note_color_settings_actors(index, actors);
            return;
        }
        if let Panel::ScrollModifierSettings(index) = panel {
            self.scroll_modifier_actors(index, actors);
            return;
        }
        if let Panel::KeyBindingSettings(index) = panel {
            self.key_binding_settings_actors(index, actors);
            return;
        }
        if let Panel::DensitySettings(index) = panel {
            self.density_settings_actors(index, actors);
            return;
        }
        if let Panel::AudioSettings(index) = panel {
            self.audio_settings_actors(index, actors);
            return;
        }
        if let Panel::StreamSettings(index) = panel {
            self.stream_settings_actors(index, actors);
            return;
        }
        if let Panel::SelectionSettings(index) = panel {
            self.selection_settings_actors(index, actors);
            return;
        }
        if let Panel::DarkSettings(index) = panel {
            self.dark_settings_actors(index, actors);
            return;
        }
        if let Panel::ReceptorSettings(index) = panel {
            self.receptor_settings_actors(index, actors);
            return;
        }
        if let Panel::MinimapOptions(index) = panel {
            self.minimap_options_actors(index, actors);
            return;
        }
        if let Panel::MinimapSettings(index) = panel {
            self.minimap_settings_actors(index, actors);
            return;
        }
        if matches!(panel, Panel::ChartEventCopy) {
            self.chart_event_copy_actors(actors);
            return;
        }
        if matches!(panel, Panel::ChartList) {
            self.chart_list_actors(actors);
            return;
        }
        if matches!(panel, Panel::EventSelection) {
            self.event_selection_actors(actors);
            return;
        }
        if matches!(panel, Panel::Analysis) {
            self.analysis_actors(actors);
            return;
        }
        let profile_keys: Vec<&str> = self
            .profile_edit
            .as_ref()
            .map(|draft| {
                let mut keys = vec!["ProfileEditField"; draft.editor.fields().len()];
                keys.extend([
                    "ExpressionEditSaveCopy",
                    "ExpressionEditCancel",
                    "ProfileEditName",
                    "ProfileEditSaveOriginal",
                    "ProfileEditDescription",
                ]);
                if draft.supports_travel_speed() {
                    keys.extend(["ProfileSpeedOpen", "ProfileWeightsOpen"]);
                }
                keys.extend([
                    "ProfileRestoreDefaults",
                    "ProfileUndoSave",
                    "ProfileRedoSave",
                    "ProfileDeleteOpen",
                    "ProfileImportOpen",
                    "ProfileExportOpen",
                ]);
                keys
            })
            .unwrap_or_default();
        let profile_rows = self
            .profile_edit
            .as_ref()
            .map(profile_edit::Draft::visible_rows)
            .unwrap_or_default();
        let profile_keys: Vec<_> = profile_rows
            .iter()
            .map(|index| profile_keys[*index])
            .collect();
        let keys: &[&str] = match panel {
            Panel::UpdateNotice(_)
            | Panel::ExternalFile(_)
            | Panel::FileMenu(_)
            | Panel::FileOpen(_)
            | Panel::FileRecent(_)
            | Panel::FileUnsaved(_)
            | Panel::FileDiscard
            | Panel::FileLoading => &[],
            Panel::SmAuthoring(_)
            | Panel::OutputSettings(_)
            | Panel::OutputLoss(_)
            | Panel::SaveAsDestination(_)
            | Panel::SaveAsReview(_)
            | Panel::SaveAsPending(_) => &[],
            Panel::Analysis
            | Panel::EventSelection
            | Panel::ChartList
            | Panel::ChartEventCopy
            | Panel::PackProperties
            | Panel::PackSongList
            | Panel::MinimapSettings(_)
            | Panel::MinimapOptions(_)
            | Panel::DensitySettings(_)
            | Panel::StreamSettings(_)
            | Panel::SelectionSettings(_)
            | Panel::DarkSettings(_)
            | Panel::ReceptorSettings(_)
            | Panel::NoteColorSettings(_)
            | Panel::ScrollModifierSettings(_)
            | Panel::KeyBindingSettings(_) => &[],
            Panel::SourcePreferencesImport(_) => &source_preferences::IMPORT_KEYS,
            Panel::SourcePreferencesReview(_) => &source_preferences::REVIEW_KEYS,
            Panel::GeneralOptions(_) => &general_options::GENERAL_KEYS,
            Panel::OptionsSettings(_) => &options_values::DISPLAY_KEYS,
            Panel::DeleteChart(_) => &["KeepEditing", "DeleteChartConfirm"],
            Panel::Ftue(_)
            | Panel::Performance(_)
            | Panel::Log
            | Panel::WindowLayout(_)
            | Panel::Hotbar(_)
            | Panel::EditorHelp(_)
            | Panel::EditorAbout(_) => unreachable!("log/help actors dispatched above"),
            Panel::EmptyMenu(_) => EMPTY_MENU_KEYS,
            Panel::NewChart(_) => &["NewChartLayout", "NewChartApply", "KeepEditing"],
            Panel::Menu(_) => &[
                "Resume",
                "Save",
                "Undo",
                "Redo",
                "Transforms",
                "GenerateChart",
                "GeneratePattern",
                "RegeneratePatternsMenu",
                "EditPatternMarker",
                "ChartProperties",
                "GenerateChartSet",
                "SaveDraft",
                "ToggleHelp",
                "Close",
                "AnalysisTitle",
                "DuplicateChart",
                "ChartListOpen",
                "ChartEventCopyOpen",
                "PackPropertiesOpen",
                "PackSongsOpen",
                "ReceptorSettingsOpen",
                "NoteColorSettingsOpen",
                "SaveAsOpen",
                "KeyBindingSettingsOpen",
                "OutputOpen",
                "FileMenuTitle",
                "DensitySettingsOpen",
                "DarkSettingsOpen",
                "StreamSettingsOpen",
                "DisplayOptionsOpen",
                "GeneralOptionsOpen",
                "LogOpenPanel",
                "EditorHelpOpen",
                "PerformanceOpen",
                "ProfileManagerOpen",
                "AssistantTitle",
            ],
            Panel::Transforms(_) => &[
                "Mirror",
                "Flip",
                "ShiftEarlier",
                "ShiftLater",
                "ShiftLanesLeft",
                "ShiftLanesRight",
                "WrapLanesLeft",
                "WrapLanesRight",
                "MirrorAndFlip",
                "NoteConversionOpen",
                "NoteOwnersOpen",
                "NoteAttributesOpen",
            ],
            Panel::Unsaved(_) => &["KeepEditing", "SaveAndClose", "Discard"],
            Panel::ConfirmDiscard => &["ConfirmDiscard"],
            Panel::Regeneration(_) => &["RegeneratePattern", "RegeneratePatternSet", "KeepEditing"],
            Panel::PatternSet(_) => &[
                "PatternSetMarker",
                "PatternSetSelected",
                "PatternSetAll",
                "PatternSetNone",
                "PatternSetArea",
                "PatternSetStart",
                "KeepEditing",
            ],
            Panel::Batch(_) => &[
                "BatchSource",
                "GenerationTarget",
                "GenerationPreset",
                "GenerationSeed",
                "AutogenTemporaryOverrides",
                "BatchStart",
                "KeepEditing",
                "AutogenSourceExpression",
            ],
            Panel::Generation(_) => &[
                "GenerationTarget",
                "GenerationPreset",
                "GenerationSeed",
                "GenerationStart",
                "KeepEditing",
                "AutogenTemporaryOverrides",
                "AutogenSourceExpression",
                "AutogenSourceChart",
            ],
            Panel::Pattern(_) => &[
                "PatternRange",
                "PatternSubdivision",
                "GenerationPreset",
                "GenerationSeed",
                "PatternIncludeStart",
                "PatternIncludeEnd",
                "PatternIgnoreDistribution",
                "GenerationStart",
                "KeepEditing",
            ],
            Panel::Marker(_) => &[
                "MarkerStart",
                "MarkerLength",
                "GenerationSeed",
                "PatternIncludeStart",
                "PatternIncludeEnd",
                "PatternIgnoreDistribution",
                "MarkerSave",
                "MarkerDelete",
                "KeepEditing",
                "MarkerClearNotes",
                "MarkerPrevious",
                "MarkerNext",
                "MarkerProfiles",
                "MarkerGenerate",
                "MarkerNewSeed",
                "MarkerNewSeedGenerate",
            ],
            Panel::NoteOwners(_) => &[
                "NoteOwnersMode",
                "NoteOwnersA",
                "NoteOwnersB",
                "NoteOwnersCount",
                "NoteOwnersApply",
                "KeepEditing",
            ],
            Panel::Attacks(_) => &[
                "AttackScope",
                "AttackEvent",
                "AttackModifier",
                "AttackTime",
                "AttackName",
                "AttackLevel",
                "AttackSpeed",
                "AttackLength",
                "AttackAddModifier",
                "AttackDeleteModifier",
                "AttackAddEvent",
                "AttackDeleteEvent",
                "AttacksApply",
                "AttacksCancel",
            ],
            Panel::NoteAttributes(_) if self.note_attribute_typed => &[
                "NoteAttributesLane",
                "NoteAttributesEndpoint",
                "NoteAttributesVisibility",
                "NoteAttributesFake",
                "NoteAttributesReserved",
                "NoteAttributesRaw",
                "NoteAttributesApply",
                "NoteAttributesCancel",
            ],
            Panel::NoteAttributes(_) => &[
                "NoteAttributesLane",
                "NoteAttributesHead",
                "NoteAttributesTail",
                "NoteAttributesApply",
                "NoteAttributesCancel",
            ],
            Panel::SelectionPresets(_) => &[
                "SelectionPresetsType",
                "SelectionPresetsPlayer",
                "SelectionPresetsMode",
                "SelectionPresetsApply",
                "KeepEditing",
            ],
            Panel::TimingConversion(_) => &[
                "TimingConversionDirection",
                "TimingConversionScope",
                "TimingConversionReview",
                "TimingConversionCollision",
                "TimingConversionApply",
                "KeepEditing",
            ],
            Panel::SelectedTransformReview(_) => &[
                "SelectedTransformOperation",
                "NoteOperationScope",
                "SelectedTransformPlayerA",
                "SelectedTransformPlayerB",
                "SelectedTransformPrepare",
                "SelectedTransformEffect",
                "SelectedTransformApply",
                "KeepEditing",
            ],
            Panel::PatternActions(_) => &[
                "PatternActionsKind",
                "PatternActionsScope",
                "PatternActionsPrepare",
                "PatternActionsSeedHistory",
                "PatternActionsStart",
                "KeepEditing",
            ],
            Panel::QuickAdd(_) => &[
                "QuickAddKind",
                "QuickAddRow",
                "QuickAddPrepare",
                "QuickAddApply",
                "KeepEditing",
            ],
            Panel::ShiftAll(_) => &[
                "ShiftAllDirection",
                "ShiftAllPrepare",
                "ShiftAllApply",
                "KeepEditing",
            ],
            Panel::NoteOperationReview(_) => &[
                "NoteOperationKind",
                "NoteOperationScope",
                "NoteOperationPrepare",
                "NoteOperationApply",
                "KeepEditing",
            ],
            Panel::NoteConversion(_) => &[
                "NoteConversionFrom",
                "NoteConversionTo",
                "NoteConversionDuration",
                "NoteConversionApply",
                "KeepEditing",
                "NoteSwapPair",
                "NoteSwapApply",
            ],
            Panel::ConversionProfiles(_) => &[
                "GenerationPerformedProfile",
                "GenerationExpressionProfile",
                "ConversionProfileUse",
                "ProfileBack",
                "ProfileEditPerformed",
                "ExpressionEditOpen",
            ],
            Panel::TimingMigration(_) => &["LegacyTimingApply", "LegacyTimingCancel"],
            Panel::WaveformColors(_) => &[
                "WaveformColorMode",
                "WaveformColorDarken",
                "WaveformDenseRed",
                "WaveformDenseGreen",
                "WaveformDenseBlue",
                "WaveformDenseAlpha",
                "WaveformSparseRed",
                "WaveformSparseGreen",
                "WaveformSparseBlue",
                "WaveformSparseAlpha",
                "WaveformBackgroundRed",
                "WaveformBackgroundGreen",
                "WaveformBackgroundBlue",
                "WaveformBackgroundAlpha",
                "WaveformColorsBack",
            ],
            Panel::WaveformSettings(_) => &[
                "WaveformSettingShow",
                "WaveformSettingEnabled",
                "WaveformSettingWidth",
                "WaveformSettingDense",
                "WaveformSettingScroll",
                "WaveformScaleWithZoom",
                "WaveformSizeToChart",
                "WaveformDrawLocation",
                "WaveformLoadingParallelism",
                "WaveformAntialias",
                "WaveformSubpix",
                "WaveformEdgeThreshold",
                "WaveformEdgeThresholdMin",
                "WaveformSettingsDefaults",
                "WaveformSettingsSave",
                "WaveformSettingsCancel",
            ],
            Panel::ScrollValues(_) => &[
                "ScrollTimeSpeed",
                "ScrollRowSpeed",
                "ScrollVariableSpeed",
                "ScrollReverse",
            ],
            Panel::ScrollSettings(_) => &[
                "ScrollStopPlayback",
                "ScrollStopDragging",
                "ScrollSettingsDefaults",
                "ScrollSettingsSave",
                "ScrollSettingsCancel",
                "ScrollWheelTimeValue",
                "ScrollWheelRowValue",
            ],
            Panel::ZoomSettings(_) => &[
                "ZoomDuration",
                "ZoomMultiplier",
                "ZoomSizeCap",
                "ZoomLimited",
                "ZoomSettingsDefaults",
                "ZoomSettingsSave",
                "ZoomSettingsCancel",
            ],
            Panel::AudioSettings(_) => &[
                "AudioFadeIn",
                "AudioFadeOut",
                "AudioMusicRate",
                "AudioSettingsDefaults",
                "AudioSettingsApply",
                "AudioSettingsCancel",
            ],
            Panel::SongSample(_) => &[
                "SongSampleStart",
                "SongSampleLength",
                "SongLastSecondHint",
                "SongSampleBack",
            ],
            Panel::SongProperties(_) => &[
                "SongSyncOffset",
                "SongPropertiesApply",
                "SongPropertiesCancel",
                "SongTextOpen",
                "SongMusicOffset",
                "SongItgApply",
                "SongTimingChart",
                "SongSelectable",
            ],
            Panel::Timing(_) => &[
                "TimingScope",
                "TimingBeat",
                "TimingBpm",
                "TimingSet",
                "TimingRemove",
                "TimingMove",
                "TimingPrevious",
                "TimingNext",
                "TimingAccept",
                "TimingCancel",
                "AttacksOpen",
            ],
            Panel::SongText(_) => &[
                "SongTitle",
                "SongSubtitle",
                "SongArtist",
                "SongCredit",
                "SongGenre",
                "SongOrigin",
                "SongTitleTranslit",
                "SongSubtitleTranslit",
                "SongArtistTranslit",
                "SongMusic",
                "SongPreviewMusic",
                "SongBanner",
                "SongBackground",
                "SongCdTitle",
                "SongJacket",
                "SongCdImage",
                "SongDiscImage",
                "SongPreviewVideo",
                "SongLyrics",
                "SongTextBack",
            ],
            Panel::ChartText(_) => &[
                "ChartName",
                "ChartDescription",
                "ChartCredit",
                "ChartStyle",
                "ChartMusic",
                "ChartTextBack",
            ],
            Panel::ProfileEdit(_) => &profile_keys,
            Panel::ProfileText => self.profile_text_keys(),
            Panel::ProfileWeights(_) => &[
                "ProfileWeightsLayout",
                "ProfileWeightsState",
                "ProfileWeightsAdd",
                "ProfileWeightsRemove",
                "ProfileWeightsReturn",
            ],
            Panel::ProfileDelete(_) => &["ProfileDeleteCancel", "ProfileDeleteConfirm"],
            Panel::ProfileDefaults(_) => &["ProfileDefaultsApply", "ProfileDefaultsCancel"],
            Panel::ProfileSpeed(_) => &[
                "ProfileSpeedSubdivision",
                "ProfileSpeedMin",
                "ProfileSpeedMax",
                "ProfileSpeedMinSeconds",
                "ProfileSpeedMaxSeconds",
                "ProfileSpeedStage",
                "ProfileSpeedCancel",
            ],
            Panel::DisplayTempo(_) => &[
                "DisplayTempoMode",
                "DisplayTempoMin",
                "DisplayTempoRange",
                "DisplayTempoMax",
                "DisplayTempoStage",
                "DisplayTempoCancel",
            ],
            Panel::ChartProperties(_) if self.workspace.can_normalize_stepf2_chart() => &[
                "ChartChooseExpression",
                "ChartUseOffset",
                "ChartMusicOffset",
                "ChartEffectiveOffset",
                "ChartApplyProperties",
                "KeepEditing",
                "TimingOpen",
                "ChartDifficulty",
                "ChartRating",
                "ChartTextOpen",
                "DisplayTempoOpen",
                "StepF2NormalizeOpen",
            ],
            Panel::ChartProperties(_) => &[
                "ChartChooseExpression",
                "ChartUseOffset",
                "ChartMusicOffset",
                "ChartEffectiveOffset",
                "ChartApplyProperties",
                "KeepEditing",
                "TimingOpen",
                "ChartDifficulty",
                "ChartRating",
                "ChartTextOpen",
                "DisplayTempoOpen",
            ],
            Panel::ChartExpression(_) => {
                if self.autogen_expression_back.is_some() {
                    &[
                        "ProfileExpression",
                        "AutogenApplySourceExpression",
                        "ProfileBack",
                        "ExpressionEditOpen",
                    ]
                } else {
                    &[
                        "ProfileExpression",
                        "ChartStageExpression",
                        "ProfileBack",
                        "ExpressionEditOpen",
                    ]
                }
            }
            Panel::Profiles(_) if matches!(self.catalog_target, ProfileTarget::Application) => &[
                "ProfilePattern",
                "ProfilePerformed",
                "ProfileExpression",
                "KeepEditing",
                "ProfileBack",
                "ProfileEditPattern",
                "ProfileEditPerformed",
                "ExpressionEditOpen",
            ],
            Panel::Profiles(_) => &[
                "ProfilePattern",
                "ProfilePerformed",
                "ProfileExpression",
                "ProfileStage",
                "ProfileBack",
                "ProfileEditPattern",
                "ProfileEditPerformed",
                "ExpressionEditOpen",
            ],
            Panel::ConfirmMarkerDelete => &["MarkerConfirmDelete"],
            Panel::Generating => &["GenerationCancel"],
            Panel::GenerationPreview(_) if matches!(&self.preview,Some(GenerationPreview::Batch {preview,..}) if preview.report().generated == 0) => {
                &["GenerationDiscard"]
            }
            Panel::GenerationPreview(_) => &["GenerationApply", "GenerationDiscard"],
        };
        let selected = match panel {
            Panel::SmAuthoring(i)
            | Panel::UpdateNotice(i)
            | Panel::ExternalFile(i)
            | Panel::OutputSettings(i)
            | Panel::OutputLoss(i)
            | Panel::SaveAsDestination(i)
            | Panel::SaveAsReview(i)
            | Panel::SaveAsPending(i)
            | Panel::EmptyMenu(i)
            | Panel::DeleteChart(i)
            | Panel::NewChart(i)
            | Panel::Menu(i)
            | Panel::NoteOwners(i)
            | Panel::Attacks(i)
            | Panel::NoteAttributes(i)
            | Panel::SelectionPresets(i)
            | Panel::TimingConversion(i)
            | Panel::SelectedTransformReview(i)
            | Panel::PatternActions(i)
            | Panel::QuickAdd(i)
            | Panel::ShiftAll(i)
            | Panel::NoteOperationReview(i)
            | Panel::NoteConversion(i)
            | Panel::Transforms(i)
            | Panel::Unsaved(i)
            | Panel::Pattern(i)
            | Panel::Marker(i)
            | Panel::Profiles(i)
            | Panel::TimingMigration(i)
            | Panel::Timing(i)
            | Panel::ProfileWeights(i)
            | Panel::ProfileDelete(i)
            | Panel::ProfileDefaults(i)
            | Panel::ProfileSpeed(i)
            | Panel::ProfileEdit(i)
            | Panel::DisplayTempo(i)
            | Panel::ChartProperties(i)
            | Panel::ChartText(i)
            | Panel::SongText(i)
            | Panel::SongProperties(i)
            | Panel::SongSample(i)
            | Panel::ScrollValues(i)
            | Panel::ScrollSettings(i)
            | Panel::MinimapOptions(i)
            | Panel::MinimapSettings(i)
            | Panel::ScrollModifierSettings(i)
            | Panel::KeyBindingSettings(i)
            | Panel::DensitySettings(i)
            | Panel::StreamSettings(i)
            | Panel::SelectionSettings(i)
            | Panel::WindowLayout(i)
            | Panel::Ftue(i)
            | Panel::Performance(i)
            | Panel::SourcePreferencesImport(i)
            | Panel::SourcePreferencesReview(i)
            | Panel::GeneralOptions(i)
            | Panel::OptionsSettings(i)
            | Panel::DarkSettings(i)
            | Panel::ReceptorSettings(i)
            | Panel::NoteColorSettings(i)
            | Panel::ZoomSettings(i)
            | Panel::AudioSettings(i)
            | Panel::WaveformSettings(i)
            | Panel::WaveformColors(i)
            | Panel::ChartExpression(i)
            | Panel::ConversionProfiles(i)
            | Panel::Generation(i)
            | Panel::Batch(i)
            | Panel::Regeneration(i)
            | Panel::PatternSet(i)
            | Panel::GenerationPreview(i) => i,
            _ => 0,
        };
        let selected = if matches!(panel, Panel::ProfileEdit(_)) {
            profile_rows
                .iter()
                .position(|row| *row == selected)
                .unwrap_or(0)
        } else {
            selected
        };
        let menu_start = if matches!(
            panel,
            Panel::Menu(_)
                | Panel::Attacks(_)
                | Panel::SongText(_)
                | Panel::WaveformColors(_)
                | Panel::ProfileEdit(_)
        ) {
            selected / 8 * 8
        } else {
            0
        };
        let visible_keys = if matches!(
            panel,
            Panel::Menu(_)
                | Panel::Attacks(_)
                | Panel::SongText(_)
                | Panel::WaveformColors(_)
                | Panel::ProfileEdit(_)
        ) {
            keys.len().saturating_sub(menu_start).min(8)
        } else {
            keys.len()
        };
        let previewing = matches!(panel, Panel::GenerationPreview(_));
        let side_panel = self.pattern_set_side_panel();
        let panel_width = if side_panel {
            360.0
        } else if previewing {
            screen_width() - 30.0
        } else {
            520.0
        };
        let panel_x = if side_panel {
            screen_width() - 195.0
        } else {
            screen_width() * 0.5
        };
        let extra_height = if matches!(panel, Panel::SongText(_)) {
            100.0
        } else if side_panel {
            220.0
        } else if previewing {
            128.0
        } else if matches!(panel, Panel::NewChart(_) | Panel::DeleteChart(_)) {
            85.0
        } else if matches!(panel, Panel::TimingMigration(_)) {
            125.0
        } else if matches!(panel, Panel::Timing(_)) {
            36.0
        } else {
            0.0
        };
        let menu_footer = if matches!(
            panel,
            Panel::Menu(_)
                | Panel::Attacks(_)
                | Panel::SongText(_)
                | Panel::WaveformColors(_)
                | Panel::ProfileEdit(_)
        ) {
            24.0
        } else {
            0.0
        };
        let row_height = if matches!(panel, Panel::ChartProperties(_)) {
            26.0
        } else {
            32.0
        };
        let panel_height = visible_keys as f32 * row_height + 30.0 + extra_height + menu_footer;
        let panel_y = if previewing && !side_panel {
            screen_height() - panel_height * 0.5 - 8.0
        } else {
            screen_height() * 0.5
        };
        actors.push(act!(quad: xy(panel_x, panel_y): setsize(panel_width, panel_height): diffuse(0.08, 0.1, 0.15, 1.0): z(8020)));
        if matches!(panel, Panel::SongText(_)) {
            self.image_preview_actors(
                actors,
                panel_x,
                panel_y - panel_height * 0.5 + 43.0,
                panel_width - 24.0,
            );
        }
        if matches!(
            panel,
            Panel::Menu(_)
                | Panel::Attacks(_)
                | Panel::SongText(_)
                | Panel::WaveformColors(_)
                | Panel::ProfileEdit(_)
        ) {
            let page = i18n::tr_fmt(
                "Edition",
                if matches!(panel, Panel::WaveformColors(_)) {
                    "WaveformColorsPage"
                } else if matches!(panel, Panel::SongText(_)) {
                    "TextFieldsPage"
                } else {
                    "MenuPage"
                },
                &[
                    ("page", &(selected / 8 + 1).to_string()),
                    ("pages", &keys.len().div_ceil(8).to_string()),
                ],
            );
            actors.push(act!(text: font("miso"): settext(page): align(0.5,0.5): xy(panel_x,panel_y+panel_height*0.5-10.0): zoom(0.45): z(8021)));
        }
        if matches!(panel, Panel::DeleteChart(_)) {
            let summary = self.deletion_summary();
            actors.push(act!(text: font("miso"): settext(summary): align(0.5,0.0): xy(panel_x,panel_y-panel_height*0.5+12.0): zoom(0.65): wrapwidthpixels((panel_width-30.0)/0.65): maxwidth(panel_width-30.0): maxheight(70.0): z(8021)));
        }
        if matches!(panel, Panel::NewChart(_)) {
            let summary = self.new_chart_summary();
            actors.push(act!(text: font("miso"): settext(summary): align(0.5,0.0): xy(panel_x,panel_y-panel_height*0.5+12.0): zoom(0.65): wrapwidthpixels((panel_width-30.0)/0.65): maxwidth(panel_width-30.0): maxheight(70.0): z(8021)));
        }
        if matches!(panel, Panel::TimingMigration(_)) {
            let summary = self.timing_migration_summary();
            actors.push(act!(text: font("miso"): settext(summary): align(0.5,0.0): xy(panel_x,panel_y-panel_height*0.5+10.0): zoom(0.65): wrapwidthpixels((panel_width-30.0)/0.65): maxwidth(panel_width-30.0): maxheight(110.0): z(8021)));
        }
        if matches!(panel, Panel::Timing(_)) {
            let heading = self.timing_heading();
            actors.push(act!(text: font("miso"): settext(heading): align(0.5,0.0): xy(panel_x,panel_y-panel_height*0.5+10.0): zoom(0.65): maxwidth(panel_width-30.0): z(8021)));
        }
        if let Some(preview) = self.preview.as_ref().filter(|_| previewing) {
            if let GenerationPreview::PatternSet { preview, entry } = preview {
                let summary = self.pattern_set_summary(preview, *entry);
                actors.push(act!(text: font("miso"): settext(summary): align(0.5,0.0): xy(panel_x,panel_y-panel_height*0.5+10.0): zoom(0.6): wrapwidthpixels((panel_width-30.0)/0.6): maxwidth(panel_width-30.0): maxheight(extra_height-20.0): z(8021)));
            } else if let GenerationPreview::Batch { preview, entry } = preview {
                let summary = self.batch_summary(preview, *entry);
                actors.push(act!(text: font("miso"): settext(summary): align(0.5,0.0): xy(screen_width()*0.5,panel_y-panel_height*0.5+10.0): zoom(0.6): wrapwidthpixels((screen_width()-60.0)/0.6): maxwidth(screen_width()-60.0): maxheight(110.0): z(8021)));
            } else if let GenerationPreview::Clear(preview) = preview {
                let report = preview.report();
                let summary = i18n::tr_fmt(
                    "Edition",
                    "MarkerClearSummary",
                    &[
                        ("removed", &report.removed.to_string()),
                        ("shortened", &report.shortened_holds.to_string()),
                        ("issues", &preview.profile_issues().len().to_string()),
                    ],
                );
                actors.push(act!(text: font("miso"): settext(summary): align(0.5, 0.0): xy(screen_width()*0.5,panel_y-panel_height*0.5+10.0): zoom(0.6): z(8021)));
            } else if let GenerationPreview::Chart(preview) = preview {
                let report = preview.report();
                let summary = i18n::tr_fmt(
                    "Edition",
                    "GenerationSummary",
                    &[
                        ("layout", preview.target_layout()),
                        ("seed", &preview.seed().to_string()),
                        ("notes", &report.notes.to_string()),
                        ("source_notes", &report.source_notes.to_string()),
                        ("source_mines", &report.source_mines.to_string()),
                        ("mines", &report.mines.to_string()),
                        ("skipped", &report.skipped_events.to_string()),
                        ("dropped", &report.dropped_mines.to_string()),
                        ("merged", &report.merged_mines.to_string()),
                        ("keysounds", &report.ignored_keysounds.to_string()),
                    ],
                );
                actors.push(act!(text: font("miso"): settext(summary): align(0.5, 0.0): xy(screen_width() * 0.5, panel_y - panel_height * 0.5 + 10.0): zoom(0.6): z(8021)));
                if !preview.profile_issues().is_empty() {
                    let issues = i18n::tr_fmt(
                        "Edition",
                        "PatternProfileIssues",
                        &[("count", &preview.profile_issues().len().to_string())],
                    );
                    actors.push(act!(text: font("miso"): settext(issues): align(0.5, 0.0): xy(screen_width()*0.5,panel_y-panel_height*0.5+86.0): zoom(0.6): z(8021)));
                }
                if report.empty {
                    actors.push(act!(text: font("miso"): settext(i18n::tr("Edition", "GenerationEmpty")): align(0.5, 0.5): xy(screen_width() * 0.5, panel_y - panel_height * 0.5 + 108.0): zoom(0.6): diffuse(1.0, 0.65, 0.3, 1.0): z(8021)));
                }
            } else if let GenerationPreview::Pattern(preview) = preview {
                let report = preview.deletions();
                let mut warnings = if preview.generated().warnings.is_empty() {
                    i18n::tr("Edition", "PatternNoWarnings").to_string()
                } else {
                    preview.generated().warnings.iter().map(|warning|i18n::tr("Edition",match warning {
                        deadsync_editor::generation::pattern::EndWarning::RelaxedToOneFoot=>"PatternRelaxed",
                        deadsync_editor::generation::pattern::EndWarning::FollowingFootingUnreachable=>"PatternUnreachable",
                    }).to_string()).collect::<Vec<_>>().join(" ")
                };
                if !preview.profile_issues().is_empty() {
                    warnings.push('\n');
                    warnings.push_str(&i18n::tr_fmt(
                        "Edition",
                        "PatternProfileIssues",
                        &[("count", &preview.profile_issues().len().to_string())],
                    ));
                }
                let summary = i18n::tr_fmt(
                    "Edition",
                    "PatternSummary",
                    &[
                        (
                            "start",
                            &format!("{:.3}", preview.generated().start as f64 / 48.0),
                        ),
                        (
                            "end",
                            &format!("{:.3}", preview.generated().end as f64 / 48.0),
                        ),
                        ("steps", &preview.generated().steps.len().to_string()),
                        ("removed", &report.removed.to_string()),
                        ("shortened", &report.shortened_holds.to_string()),
                        ("nps", &format!("{:.2}", preview.average_nps())),
                        ("warnings", &warnings),
                    ],
                );
                actors.push(act!(text: font("miso"): settext(summary): align(0.5, 0.0): xy(screen_width()*0.5,panel_y-panel_height*0.5+10.0): zoom(0.6): z(8021)));
            }
        }
        for (index, key) in keys.iter().enumerate().skip(menu_start).take(visible_keys) {
            let ui_row_start = actors.len();
            let color = if index == selected {
                [1.0, 0.85, 0.25, 1.0]
            } else {
                [0.8, 0.8, 0.85, 1.0]
            };
            let label = if let Some(label) = self.preference_numeric_label(index) {
                label
            } else if (matches!(panel, Panel::ChartText(_)) && index < 5)
                || (matches!(panel, Panel::SongText(_))
                    && index < deadsync_editor::song_text::Field::ALL.len())
            {
                self.text_field_label(index)
            } else if matches!(panel, Panel::ProfileText) && index == 0 {
                self.profile_text_label()
            } else if matches!(panel, Panel::ProfileWeights(_)) {
                self.profile_weights_label(index, key)
            } else if matches!(panel, Panel::ProfileSpeed(_)) {
                self.profile_speed_label(index, key)
            } else if matches!(panel, Panel::NoteOwners(_)) {
                self.note_owners_label(index, key)
            } else if matches!(panel, Panel::Attacks(_)) {
                self.attack_label(index, key)
            } else if matches!(panel, Panel::NoteAttributes(_)) {
                self.note_attributes_label(index, key)
            } else if matches!(panel, Panel::SelectionPresets(_)) {
                self.selection_presets_label(index, key)
            } else if matches!(panel, Panel::TimingConversion(_)) {
                self.timing_conversion_label(index, key)
            } else if matches!(panel, Panel::SelectedTransformReview(_)) {
                self.selected_transform_review_label(index, key)
            } else if matches!(panel, Panel::PatternActions(_)) {
                self.pattern_actions_label(index, key)
            } else if matches!(panel, Panel::QuickAdd(_)) {
                self.quick_add_label(index, key)
            } else if matches!(panel, Panel::ShiftAll(_)) {
                self.shift_all_label(index, key)
            } else if matches!(panel, Panel::NoteOperationReview(_)) {
                self.note_operation_review_label(index, key)
            } else if matches!(panel, Panel::NoteConversion(_)) {
                self.note_conversion_label(index, key)
            } else if matches!(panel, Panel::ProfileEdit(_)) {
                self.profile_edit_label(profile_rows[index], key)
            } else if matches!(panel, Panel::DisplayTempo(_)) {
                self.display_tempo_label(index, key)
            } else if matches!(panel, Panel::ChartProperties(_)) && index == 7 {
                self.chart_difficulty_label()
            } else if matches!(panel, Panel::ChartProperties(_)) && index == 8 {
                self.chart_rating_label()
            } else if matches!(panel, Panel::NewChart(_)) && index == 0 {
                self.new_chart_label()
            } else if matches!(panel, Panel::ConversionProfiles(_)) && index < 2 {
                let value = self
                    .profile_selection
                    .as_ref()
                    .and_then(|settings| {
                        let (selected, kind, default) = if index == 0 {
                            (
                                settings.performed,
                                ProfileKind::Performed,
                                "ConversionPresetDefault",
                            )
                        } else {
                            (
                                settings.expressed,
                                ProfileKind::Expressed,
                                "ConversionExpressionDefault",
                            )
                        };
                        match selected? {
                            0 => Some(i18n::tr("Edition", default).to_string()),
                            selected => settings
                                .catalog
                                .entries(kind)
                                .get(selected - 1)
                                .map(profile_entry_name),
                        }
                    })
                    .unwrap_or_else(|| i18n::tr("Edition", "ProfileMissing").to_string());
                i18n::tr_fmt("Edition", key, &[("value", &value)])
            } else if matches!(panel, Panel::ChartProperties(_)) && (1..=3).contains(&index) {
                let value = self
                    .chart_properties
                    .as_ref()
                    .map(|draft| match index {
                        1 => i18n::tr(
                            "Edition",
                            if draft.uses_chart_offset() {
                                "PatternYes"
                            } else {
                                "PatternNo"
                            },
                        )
                        .to_string(),
                        2 => format!("{:.6}", draft.music_offset()),
                        _ => format!("{:.6}", draft.effective_music_offset()),
                    })
                    .unwrap_or_default();
                let label = i18n::tr_fmt("Edition", key, &[("value", &value)]);
                if index == 2
                    && self
                        .chart_properties
                        .as_ref()
                        .is_some_and(|draft| !draft.uses_chart_offset())
                {
                    i18n::tr_fmt("Edition", "PreferenceReadOnlyMode", &[("value", &label)])
                } else {
                    label
                }
            } else if (matches!(panel, Panel::Profiles(_)) && index < 3)
                || (matches!(panel, Panel::ChartExpression(_)) && index == 0)
            {
                let value = self
                    .profile_selection
                    .as_ref()
                    .and_then(|settings| {
                        let (selected, kind) = match index {
                            _ if matches!(panel, Panel::ChartExpression(_)) => {
                                (settings.expressed, ProfileKind::Expressed)
                            }
                            0 => (settings.pattern, ProfileKind::Pattern),
                            1 => (settings.performed, ProfileKind::Performed),
                            _ => (settings.expressed, ProfileKind::Expressed),
                        };
                        let entries = settings.catalog.entries(kind);
                        selected.and_then(|selected| {
                            entries.get(selected).map(|entry| {
                                format!(
                                    "{}/{} {}",
                                    selected + 1,
                                    entries.len(),
                                    profile_entry_name(entry)
                                )
                            })
                        })
                    })
                    .unwrap_or_else(|| i18n::tr("Edition", "ProfileMissing").to_string());
                i18n::tr_fmt("Edition", key, &[("value", &value)])
            } else if matches!(panel, Panel::Marker(_)) {
                let value = self
                    .marker
                    .as_ref()
                    .map(|draft| match index {
                        0 => format!("{:.3}", draft.start as f64 / 48.0),
                        1 => format!("{:.3}", draft.definition.length as f64 / 48.0),
                        2 => draft.definition.random_seed.to_string(),
                        3..=5 => i18n::tr(
                            "Edition",
                            if match index {
                                3 => draft.definition.start_position_inclusive,
                                4 => draft.definition.end_position_inclusive,
                                _ => draft.definition.ignore_preceding_distribution,
                            } {
                                "PatternYes"
                            } else {
                                "PatternNo"
                            },
                        )
                        .to_string(),
                        _ => String::new(),
                    })
                    .unwrap_or_default();
                if index < 6 {
                    i18n::tr_fmt("Edition", key, &[("value", &value)])
                } else {
                    i18n::tr("Edition", key)
                }
            } else if matches!(panel, Panel::Pattern(_)) {
                let value = match index {
                    0 => format!(
                        "{:.3} - {:.3}",
                        self.pattern.span.start as f64 / 48.0,
                        self.pattern.span.end as f64 / 48.0
                    ),
                    1 => format!("1/{}", PATTERN_SUBDIVISIONS[self.pattern.subdivision] * 4),
                    2 => i18n::tr(
                        "Edition",
                        [
                            "PatternBalanced",
                            "PatternNoCandles",
                            "PatternNoInward",
                            "PatternNoTransitionLimit",
                        ][self.pattern.preset],
                    )
                    .to_string(),
                    3 => self.pattern.seed.to_string(),
                    4..=6 => i18n::tr(
                        "Edition",
                        if match index {
                            4 => self.pattern.span.include_start,
                            5 => self.pattern.span.include_end,
                            _ => self.pattern.ignore_distribution,
                        } {
                            "PatternYes"
                        } else {
                            "PatternNo"
                        },
                    )
                    .to_string(),
                    _ => String::new(),
                };
                if index < 7 {
                    i18n::tr_fmt("Edition", key, &[("value", &value)])
                } else {
                    i18n::tr("Edition", key)
                }
            } else if matches!(panel, Panel::GenerationPreview(_))
                && index == 0
                && matches!(self.preview, Some(GenerationPreview::Clear(_)))
            {
                i18n::tr("Edition", "MarkerClearApply")
            } else if matches!(panel, Panel::GenerationPreview(_))
                && index == 0
                && matches!(self.preview, Some(GenerationPreview::Pattern(_)))
            {
                i18n::tr(
                    "Edition",
                    if matches!(&self.preview,Some(GenerationPreview::Pattern(p)) if p.persists_marker())
                    {
                        "PatternApplyPersistent"
                    } else {
                        "PatternApply"
                    },
                )
            } else if matches!(panel, Panel::GenerationPreview(_))
                && index == 0
                && matches!(&self.preview,Some(GenerationPreview::Batch {preview,..}) if preview.report().generated > 0)
            {
                i18n::tr_fmt(
                    "Edition",
                    "BatchApply",
                    &[(
                        "count",
                        &self
                            .batch_preview()
                            .unwrap()
                            .0
                            .report()
                            .generated
                            .to_string(),
                    )],
                )
            } else if matches!(panel, Panel::GenerationPreview(_))
                && index == 0
                && matches!(&self.preview, Some(GenerationPreview::PatternSet { .. }))
            {
                i18n::tr("Edition", "PatternSetApply")
            } else if matches!(panel, Panel::Timing(_)) {
                self.timing_label(index, key)
            } else if matches!(panel, Panel::WaveformColors(_)) && index < 14 {
                self.waveform_colors_label(index, key)
            } else if matches!(panel, Panel::WaveformSettings(_)) && index < 13 {
                self.waveform_settings_label(index, key)
            } else if matches!(panel, Panel::ScrollValues(_)) {
                self.scroll_values_label(index)
            } else if matches!(panel, Panel::ScrollSettings(_)) && (index <= 1 || index >= 5) {
                self.scroll_settings_label(key)
            } else if matches!(
                panel,
                Panel::SourcePreferencesImport(_) | Panel::SourcePreferencesReview(_)
            ) {
                self.source_preferences_label(index, key)
            } else if matches!(panel, Panel::GeneralOptions(_)) {
                self.general_options_label(index, key)
            } else if matches!(panel, Panel::OptionsSettings(_)) {
                self.display_options_label(index, key)
            } else if matches!(panel, Panel::ZoomSettings(_)) && index < 4 {
                self.zoom_settings_label(index, key)
            } else if matches!(panel, Panel::SongSample(_)) && index < 3 {
                self.song_sample_label(index, key)
            } else if matches!(panel, Panel::SongProperties(_))
                && index == 5
                && self
                    .song_properties
                    .as_ref()
                    .is_some_and(|draft| !draft.can_apply_itg_offset())
            {
                i18n::tr_fmt(
                    "Edition",
                    "PreferenceReadOnlyMode",
                    &[("value", &i18n::tr("Edition", key))],
                )
            } else if matches!(panel, Panel::SongProperties(_)) && index == 7 {
                self.song_selectable_label(key)
            } else if matches!(panel, Panel::SongProperties(_)) && index == 6 {
                self.song_timing_label(key)
            } else if matches!(panel, Panel::SongProperties(_)) && matches!(index, 0 | 4) {
                let offset = self.song_properties.as_ref().map_or(0.0, |draft| {
                    if index == 4 {
                        draft.music_offset()
                    } else {
                        draft.sync_offset()
                    }
                });
                i18n::tr_fmt("Edition", key, &[("seconds", &format!("{offset:.6}"))])
            } else if matches!(panel, Panel::PatternSet(_)) {
                self.pattern_set_label(index, key)
            } else if matches!(panel, Panel::Batch(_)) {
                self.batch_label(index, key)
            } else if matches!(panel, Panel::Generation(_)) {
                self.generation_label(index, key)
            } else {
                i18n::tr("Edition", key)
            };
            let color = if (matches!(panel, Panel::ProfileEdit(_))
                && self
                    .profile_edit
                    .as_ref()
                    .is_some_and(|draft| !draft.row_enabled(profile_rows[index])))
                || (matches!(panel, Panel::ProfileSpeed(_))
                    && matches!(index, 0 | 1 | 2 | 5)
                    && self
                        .profile_edit
                        .as_ref()
                        .is_some_and(|draft| !draft.editor.source_travel_speed_enabled()))
            {
                [0.45, 0.47, 0.5, 1.0]
            } else {
                color
            };
            actors.push(act!(text: font("miso"): settext(label): align(0.5, 0.5): xy(panel_x, panel_y - panel_height * 0.5 + extra_height + 30.0 + (index - menu_start) as f32 * row_height): zoom(0.8): diffuse(color[0], color[1], color[2], color[3]): z(8021)));
            if matches!(panel, Panel::WaveformColors(_)) && index < 14 {
                let rgba = self.waveform_color_swatch(index);
                let y = panel_y - panel_height * 0.5
                    + extra_height
                    + 30.0
                    + (index - menu_start) as f32 * 32.0;
                actors.push(act!(quad: xy(panel_x+panel_width*0.5-20.0,y): zoomto(16.0,16.0): diffuse(rgba[0],rgba[1],rgba[2],rgba[3]): z(8022)));
            }
            if side_panel
                || matches!(
                    panel,
                    Panel::ChartText(_)
                        | Panel::SongText(_)
                        | Panel::NoteAttributes(_)
                        | Panel::Attacks(_)
                        | Panel::ProfileEdit(_)
                        | Panel::ProfileText
                )
            {
                if let Some(Actor::Text { max_width, .. }) = actors.last_mut() {
                    *max_width = Some(panel_width - 30.0);
                }
            }

            self.ui_row(actors, ui_row_start, index == selected, row_height);
        }
    }
}

fn profile_entry_name(entry: &profile_catalog::Entry) -> String {
    if let Some(builtin) = entry.builtin {
        let key = match builtin {
            BuiltinLabel::Sixteenths => "ProfileSixteenths",
            BuiltinLabel::Eighths => "ProfileEighths",
            BuiltinLabel::Balanced => "GenerationBalanced",
            BuiltinLabel::StaminaSingle => "GenerationStaminaSingle",
            BuiltinLabel::StaminaDouble => "GenerationStaminaDouble",
            BuiltinLabel::PatternBalanced => "PatternBalanced",
            BuiltinLabel::NoCandles => "PatternNoCandles",
            BuiltinLabel::NoInward => "PatternNoInward",
            BuiltinLabel::NoTransitionLimit => "PatternNoTransitionLimit",
            BuiltinLabel::Dynamic => "ProfileDynamic",
            BuiltinLabel::AggressiveBrackets => "ProfileAggressiveBrackets",
            BuiltinLabel::NoBrackets => "ProfileNoBrackets",
        };
        let label = i18n::tr("Edition", key);
        return entry
            .display
            .as_deref()
            .and_then(|display| display.strip_prefix(entry.source_name()))
            .map_or_else(|| label.to_string(), |suffix| format!("{label}{suffix}"));
    }
    entry
        .display
        .clone()
        .or_else(|| entry.name.clone())
        .unwrap_or_default()
}

fn text(actors: &mut Vec<Actor>, label: &str, x: f32, y: f32, zoom: f32, color: [f32; 4]) {
    actors.push(act!(text: font("miso"): settext(label.to_owned()): align(0.0, 0.0): xy(x, y): zoom(zoom): diffuse(color[0], color[1], color[2], color[3]): z(8006)));
}

fn player_color(player: u32) -> [f32; 4] {
    const COLORS: [[f32; 4]; 6] = [
        [0.2, 0.65, 1.0, 1.0],
        [1.0, 0.35, 0.65, 1.0],
        [0.35, 1.0, 0.55, 1.0],
        [1.0, 0.75, 0.25, 1.0],
        [0.7, 0.4, 1.0, 1.0],
        [0.3, 1.0, 1.0, 1.0],
    ];
    COLORS[player as usize % COLORS.len()]
}

fn tool_key(kind: Kind) -> &'static str {
    match kind {
        Kind::Tap => "Tap",
        Kind::Hold => "Hold",
        Kind::Roll => "Roll",
        Kind::Mine => "Mine",
        Kind::Lift => "Lift",
        Kind::Fake => "Fake",
        Kind::Keysound => "Keysound",
        Kind::Attack => "Attack",
    }
}

impl State {
    fn capture_open_context()
    -> Result<deadsync_editor::document::LoadContext, deadsync_editor::Error> {
        let context = deadsync_editor::runtime::preferences_path()
            .map(|path| {
                deadsync_editor::audio_preferences::File::open(path)?
                    .opening()
                    .map(|p| p.load_context())
            })
            .transpose();
        match context {
            Ok(context) => Ok(context.unwrap_or_default()),
            Err(error) => {
                log::warn!(
                    "Editor preferences rejected; opening explicit song with defaults: {error}"
                );
                Ok(Default::default())
            }
        }
    }

    pub fn open_with_preferences(
        path: &Path,
        chart: usize,
        preferences: &Path,
    ) -> Result<Self, deadsync_editor::Error> {
        let file = deadsync_editor::audio_preferences::File::open(preferences)?;
        let context = file.opening()?.load_context();
        let mut state = Self::from_workspace(Workspace::from_file(
            Self::open_profiled_file(path, context, deadsync_editor::runtime::configs_dir())?,
            chart,
        )?)?;
        state.configure_audio_preferences(preferences)?;
        Ok(state)
    }
}

impl State {
    pub fn preferences_load_diagnostic(&self) -> Option<&str> {
        self.preferences_load_error.as_deref()
    }
}

impl State {
    fn is_application_history_command(&self, command: Command) -> bool {
        match command {
            Command::Undo => self.workspace.file().session.can_undo_application_change(),
            Command::Redo => self.workspace.file().session.can_redo_application_change(),
            _ => false,
        }
    }
}
