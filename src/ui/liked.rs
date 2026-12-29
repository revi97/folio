use egui::RichText;

use crate::design::cards::{CardAspect, CardSpec, media_card};
use crate::design::shelves::{horizontal_shelf, shelf_header};
use crate::design::states::{ScreenState, render_state_card};
use crate::design::typography;
use crate::model::LibraryData;
use crate::theme::ThemeTokens;
use crate::ui::{DetailTarget, Screen, UiAction};

pub fn render_liked(
    ui: &mut egui::Ui,
    t: &ThemeTokens,
    lib: &LibraryData,
    screen_state: ScreenState,
    actions: &mut Vec<UiAction>,
) {
    ui.label(
        RichText::new("Liked")
            .font(typography::display(28.0))
            .color(t.text),
    );
    ui.add_space(10.0);

    if screen_state != ScreenState::Ready {
        if render_state_card(
            ui,
            t,
            screen_state,
            "No favourites yet",
            "Heart any film, show, album, or song to collect it here.",
            Some("Browse Home"),
        ) {
            actions.push(UiAction::Navigate(Screen::Home));
        }
        return;
    }

    shelf_header(ui, t, "Liked Films & Shows", None);
    horizontal_shelf(ui, "liked_video", |ui| {
        for film in lib.films.iter().filter(|f| f.liked) {
            let sub = format!("{} • {}", film.director, film.year);
            if media_card(
                ui,
                t,
                148.0,
                CardSpec {
                    title: &film.title,
                    subtitle: &sub,
                    badge: Some(&film.resolution),
                    cover_color: film.cover_color,
                    progress: film.progress,
                    liked: true,
                    offline: film.offline,
                    aspect: CardAspect::Poster,
                },
            )
            .clicked()
            {
                actions.push(UiAction::OpenDetail(DetailTarget::Film(film.id)));
            }
        }
        for show in lib.shows.iter().filter(|s| s.liked) {
            let sub = format!("{} • {} seasons", show.year, show.seasons.len());
            if media_card(
                ui,
                t,
                148.0,
                CardSpec {
                    title: &show.title,
                    subtitle: &sub,
                    badge: Some("Series"),
                    cover_color: show.cover_color,
                    progress: None,
                    liked: true,
                    offline: false,
                    aspect: CardAspect::Poster,
                },
            )
            .clicked()
            {
                actions.push(UiAction::OpenDetail(DetailTarget::Show(show.id)));
            }
        }
    });

    ui.add_space(20.0);
    shelf_header(ui, t, "Liked Albums", None);
    horizontal_shelf(ui, "liked_albums", |ui| {
        for album in lib.albums.iter().filter(|a| a.liked) {
            let sub = format!("{} • {}", album.artist, album.year);
            if media_card(
                ui,
                t,
                156.0,
                CardSpec {
                    title: &album.title,
                    subtitle: &sub,
                    badge: Some(&album.genre),
                    cover_color: album.cover_color,
                    progress: None,
                    liked: true,
                    offline: false,
                    aspect: CardAspect::Square,
                },
            )
            .clicked()
            {
                actions.push(UiAction::OpenDetail(DetailTarget::Album(album.id)));
            }
        }
    });
}
