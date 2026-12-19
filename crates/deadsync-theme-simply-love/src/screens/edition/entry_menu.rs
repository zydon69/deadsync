//! ITGmania-style entry: choose a pack, song, style and chart before opening
//! any document or audio. Publication uses the existing guarded file worker.
use super::*;
use deadsync_chart::{ChartData, SongData};
use deadsync_editor::{
    chart_creation::LAYOUTS,
    recent_songs::{SavedChart, Song},
};
use std::sync::Arc;

struct Group {
    name: String,
    songs: Vec<Arc<SongData>>,
}
pub(super) struct Menu {
    groups: Vec<Group>,
    row: usize,
    group: usize,
    song: usize,
    style: usize,
    chart: usize,
    create: Option<usize>,
    opening: bool,
}
impl Menu {
    fn song(&self) -> Option<&SongData> {
        self.groups
            .get(self.group)?
            .songs
            .get(self.song)
            .map(Arc::as_ref)
    }
    fn charts(&self) -> Vec<&ChartData> {
        self.song()
            .map(|song| {
                song.charts
                    .iter()
                    .filter(|chart| chart.chart_type == LAYOUTS[self.style])
                    .collect()
            })
            .unwrap_or_default()
    }
    fn reset_song(&mut self) {
        self.chart = 0;
        self.style = self
            .song()
            .and_then(|song| {
                song.charts
                    .iter()
                    .find_map(|chart| LAYOUTS.iter().position(|style| *style == chart.chart_type))
            })
            .unwrap_or(0);
    }
    fn cycle(&mut self, forward: bool) {
        fn step(index: &mut usize, count: usize, forward: bool) {
            if count > 0 {
                *index = (*index + if forward { 1 } else { count - 1 }) % count;
            }
        }
        match self.row {
            0 => {
                step(&mut self.group, self.groups.len(), forward);
                self.song = 0;
                self.reset_song();
            }
            1 => {
                let count = self
                    .groups
                    .get(self.group)
                    .map_or(0, |group| group.songs.len());
                step(&mut self.song, count, forward);
                self.reset_song();
            }
            2 => {
                step(&mut self.style, LAYOUTS.len(), forward);
                self.chart = 0;
            }
            3 => {
                let count = self.charts().len() + 1;
                step(&mut self.chart, count, forward);
            }
            _ => {}
        }
    }
}
impl State {
    pub(super) fn open_entry_menu(&mut self) {
        // Use the library already indexed by the game; never scan/decode songs
        // synchronously on the UI thread or hold the cache while sorting.
        let mut groups: Vec<_> = deadsync_simfile::runtime_cache::get_song_cache()
            .iter()
            .filter(|pack| !pack.songs.is_empty())
            .map(|pack| Group {
                name: pack.name.clone(),
                songs: pack.songs.clone(),
            })
            .collect();
        groups.sort_by_cached_key(|group| group.name.to_lowercase());
        for group in &mut groups {
            group
                .songs
                .sort_by_cached_key(|song| song.title.to_lowercase());
        }
        let mut menu = Menu {
            groups,
            row: 0,
            group: 0,
            song: 0,
            style: 0,
            chart: 0,
            create: None,
            opening: false,
        };
        menu.reset_song();
        self.panel = None;
        self.entry_menu = Some(menu);
        self.status = i18n::tr("Edition", "EntryMenuSelect");
    }
    pub(super) fn finish_entry_menu_open(
        &self,
        next: &mut State,
    ) -> Result<(), deadsync_editor::Error> {
        if !self.entry_menu.as_ref().is_some_and(|menu| menu.opening) {
            return Ok(());
        }
        // The gameplay cache can outlive a file edit on disk. Never silently
        // substitute a different chart when the selected descriptor disappeared.
        if let Some(menu) = self
            .entry_menu
            .as_ref()
            .filter(|menu| menu.row == 4 && menu.create.is_none())
        {
            if let Some(selected) = menu.charts().get(menu.chart) {
                let session = &next.workspace.file().session;
                let index = next
                    .workspace
                    .active_chart()
                    .ok_or(deadsync_editor::Error::ExternalChange)?;
                let key = deadsync_editor::chart_order::Key::read(
                    session.document(),
                    index,
                    0,
                    session.chart_ids()[index].clone(),
                )?;
                if key.steps_type != selected.chart_type
                    || key.difficulty
                        != deadsync_editor::chart_identity::Difficulty::ALL
                            .iter()
                            .position(|difficulty| difficulty.as_str() == selected.difficulty)
                            .unwrap_or(0) as i32
                    || key.rating != selected.meter.min(i32::MAX as u32) as i32
                    || (session.document().format != deadsync_editor::document::Format::Sm
                        && key.name != selected.chart_name)
                    || key.description != selected.description
                {
                    return Err(deadsync_editor::Error::ExternalChange);
                }
            }
        }
        if let Some(layout) = self.entry_menu.as_ref().and_then(|menu| menu.create) {
            next.open_new_chart();
            if let Some(settings) = next.new_chart.as_mut() {
                settings.layout = layout;
            }
        }
        Ok(())
    }
    pub(super) fn cancel_entry_menu_open(&mut self) {
        if let Some(menu) = self.entry_menu.as_mut() {
            menu.opening = false;
            menu.create = None;
        }
    }
    pub(super) fn entry_menu_key(&mut self, event: &RawKeyboardEvent) -> bool {
        if !event.pressed {
            return false;
        }
        if event.code == KeyCode::Escape {
            return true;
        }
        let Some(menu) = self.entry_menu.as_mut() else {
            return false;
        };
        match event.code {
            KeyCode::ArrowUp => menu.row = (menu.row + 7) % 8,
            KeyCode::ArrowDown => menu.row = (menu.row + 1) % 8,
            KeyCode::ArrowLeft | KeyCode::ArrowRight => {
                menu.cycle(event.code == KeyCode::ArrowRight)
            }
            KeyCode::Enter | KeyCode::NumpadEnter if !event.repeat => match menu.row {
                0..=3 => menu.row += 1,
                4 => {
                    let Some(song) = menu.song() else {
                        return false;
                    };
                    let file = song.simfile_path.clone();
                    let selected = menu.charts().get(menu.chart).map(|chart| SavedChart {
                        steps_type: chart.chart_type.clone(),
                        difficulty: deadsync_editor::chart_identity::Difficulty::ALL
                            .iter()
                            .position(|difficulty| difficulty.as_str() == chart.difficulty)
                            .unwrap_or(0) as i32,
                        rating: chart.meter.min(i32::MAX as u32) as i32,
                        // Gameplay names SM charts after their description;
                        // the editor keeps CHARTNAME and DESCRIPTION separate.
                        name: Some(
                            if file
                                .extension()
                                .is_some_and(|ext| ext.eq_ignore_ascii_case("sm"))
                            {
                                String::new()
                            } else {
                                chart.chart_name.clone()
                            },
                        ),
                        description: Some(chart.description.clone()),
                    });
                    let saved = selected.map(|chart| Song {
                        file: file.clone(),
                        title: Some(song.title.clone()),
                        pack: menu.groups.get(menu.group).map(|group| group.name.clone()),
                        spacing_zoom: 1.0,
                        chart_position: 0.0,
                        active: vec![chart],
                        focused: Some(0),
                    });
                    menu.create = saved.is_none().then_some(menu.style);
                    menu.opening = true;
                    self.begin_entry_open(file, saved);
                }
                5 => {
                    menu.create = None;
                    menu.opening = false;
                    self.command_file_open();
                }
                6 => {
                    menu.create = None;
                    menu.opening = false;
                    self.command_file_new();
                }
                7 => return true,
                _ => {}
            },
            _ => {}
        }
        false
    }
    pub(super) fn entry_menu_actors(&self, actors: &mut Vec<Actor>) {
        let Some(menu) = &self.entry_menu else {
            return;
        };
        let width = screen_width();
        let height = screen_height();
        actors.push(act!(quad:xy(width*0.5,height*0.5):setsize(width,height):diffuse(0.025,0.04,0.065,1.0):z(8000)));
        let label = |actors: &mut Vec<Actor>,
                     value: String,
                     x: f32,
                     y: f32,
                     size: f32,
                     max: f32,
                     color: [f32; 4]| {
            actors.push(act!(text:font("miso"):settext(value):align(0.0,0.0):xy(x,y):zoom(size):maxwidth(max):diffuse(color[0],color[1],color[2],color[3]):z(8006)));
        };
        label(
            actors,
            i18n::tr("Edition", "EntryMenuTitle").to_string(),
            24.0,
            15.0,
            1.15,
            width - 48.0,
            [0.45, 0.85, 1.0, 1.0],
        );
        label(
            actors,
            i18n::tr("Edition", "EntryMenuHelp").to_string(),
            24.0,
            52.0,
            0.7,
            width - 48.0,
            [0.8, 0.85, 0.9, 1.0],
        );
        let missing = || i18n::tr("Edition", "EntryMenuEmpty").to_string();
        let chart = menu
            .charts()
            .get(menu.chart)
            .map(|chart| {
                let name = if chart.description.is_empty() {
                    &chart.chart_name
                } else {
                    &chart.description
                };
                format!("{} {}  {}", chart.difficulty, chart.meter, name)
            })
            .unwrap_or_else(|| i18n::tr("Edition", "EntryMenuNewChart").to_string());
        let rows = [
            (
                "EntryMenuPack",
                menu.groups
                    .get(menu.group)
                    .map(|group| group.name.clone())
                    .unwrap_or_else(missing),
            ),
            (
                "EntryMenuSong",
                menu.song()
                    .map(|song| song.title.clone())
                    .unwrap_or_else(missing),
            ),
            ("EntryMenuStyle", LAYOUTS[menu.style].to_string()),
            ("EntryMenuChart", chart),
            (
                "EntryMenuAction",
                i18n::tr(
                    "Edition",
                    if menu.chart < menu.charts().len() {
                        "EntryMenuEdit"
                    } else {
                        "EntryMenuNewChart"
                    },
                )
                .to_string(),
            ),
            ("FileOpen", String::new()),
            ("FileNew", String::new()),
            ("EntryMenuBack", String::new()),
        ];
        let pitch = ((height - 180.0) / 8.0).clamp(24.0, 48.0);
        let left = 24.0;
        let value_x = (width * 0.3).max(125.0);
        for (index, (key, value)) in rows.into_iter().enumerate() {
            let y = 108.0 + index as f32 * pitch;
            if index == menu.row {
                actors.push(act!(quad:xy(width*0.5,y+pitch*0.35):setsize(width-32.0,pitch):diffuse(0.12,0.4,0.56,1.0):z(8001)));
            }
            label(
                actors,
                i18n::tr("Edition", key).to_string(),
                left,
                y,
                0.95,
                if value.is_empty() {
                    width - 48.0
                } else {
                    value_x - left - 12.0
                },
                [1.0; 4],
            );
            label(
                actors,
                value,
                value_x,
                y,
                0.95,
                width - value_x - 24.0,
                [0.85, 0.95, 1.0, 1.0],
            );
        }
        let detail = menu
            .song()
            .map(|song| song.artist.clone())
            .unwrap_or_else(|| i18n::tr("Edition", "EntryMenuEmptyHelp").to_string());
        label(
            actors,
            detail,
            left,
            height - 57.0,
            0.65,
            width - 48.0,
            [0.7, 0.8, 0.85, 1.0],
        );
        label(
            actors,
            self.status.to_string(),
            left,
            height - 30.0,
            0.6,
            width - 48.0,
            [0.9, 0.85, 0.65, 1.0],
        );
    }
}
