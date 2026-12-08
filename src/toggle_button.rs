//! # Toggle Button Widget
//!
//! A customizable toggle button widget that provides a clickable on/off control.
//!
//! The toggle button provides a traditional button-style control that maintains its state,
//! featuring different visual styles for active and inactive states. It supports text labels
//! and integrates with the framework's theming system for consistent appearance.
//!
//! This widget is part of the Kolibri embedded GUI framework's core widget set and integrates
//! with the framework's [Smartstate] system for efficient rendering.
//!
use crate::smartstate::{Container, Smartstate};
use crate::ui::{GuiError, GuiResult, Interaction, Response, Ui, Widget};
use core::cmp::max;
use embedded_graphics::draw_target::DrawTarget;
use embedded_graphics::geometry::{Point, Size};
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::PixelColor;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{PrimitiveStyleBuilder, Rectangle, RoundedRectangle};
use embedded_graphics::text::{Alignment, Baseline, Text};

/// A button widget that can be toggled on and off.
///
/// [ToggleButton] provides a clickable button that maintains an on/off state. When clicked,
/// it toggles between these states and displays different visual styles accordingly.
/// The button includes a text label and supports various interaction states like hover and click.
///
/// ## Examples
///
/// ```no_run
/// # use embedded_graphics::pixelcolor::Rgb565;
/// # use embedded_graphics_simulator::{SimulatorDisplay, OutputSettingsBuilder, Window};
/// # use kolibri_embedded_gui::style::medsize_rgb565_style;
/// # use kolibri_embedded_gui::ui::Ui;
/// # use embedded_graphics::prelude::*;
/// # use embedded_graphics::primitives::Rectangle;
/// # use embedded_iconoir::prelude::*;
/// # use kolibri_embedded_gui::ui::*;
/// # use kolibri_embedded_gui::label::*;
/// # use kolibri_embedded_gui::smartstate::*;
/// # let mut display = SimulatorDisplay::<Rgb565>::new(Size::new(320, 240));
/// # let output_settings = OutputSettingsBuilder::new().build();
/// # let mut window = Window::new("Kolibri Example", &output_settings);
/// # let mut ui = Ui::new_fullscreen(&mut display, medsize_rgb565_style());
/// # use kolibri_embedded_gui::toggle_button::ToggleButton;
/// let mut state = false;
///
/// loop {
///     // [...]
///     ui.add(ToggleButton::new("Toggle Me", &mut state));
/// }
/// ```
pub struct ToggleButton<'a> {
    label: &'a str,
    active: &'a mut bool,
    smartstate: Container<'a, Smartstate>,
    min_width: Option<u32>,
    corner_radius: Option<u32>,
}

impl<'a> ToggleButton<'a> {
    /// Creates a new [ToggleButton] with the given label and active state.
    ///
    /// The `label` parameter is the text to display on the button, and the `active`
    /// parameter is a mutable reference to a boolean that tracks the on/off state
    /// of the button.
    ///
    /// ## Examples
    ///
    /// ```no_run
    /// # use embedded_graphics::pixelcolor::Rgb565;
    /// # use embedded_graphics_simulator::{SimulatorDisplay, OutputSettingsBuilder, Window};
    /// # use kolibri_embedded_gui::style::medsize_rgb565_style;
    /// # use kolibri_embedded_gui::ui::Ui;
    /// # use embedded_graphics::prelude::*;
    /// # use embedded_graphics::primitives::Rectangle;
    /// # use embedded_iconoir::prelude::*;
    /// # use kolibri_embedded_gui::ui::*;
    /// # use kolibri_embedded_gui::label::*;
    /// # use kolibri_embedded_gui::smartstate::*;
    /// # let mut display = SimulatorDisplay::<Rgb565>::new(Size::new(320, 240));
    /// # let output_settings = OutputSettingsBuilder::new().build();
    /// # let mut window = Window::new("Kolibri Example", &output_settings);
    /// # let mut ui = Ui::new_fullscreen(&mut display, medsize_rgb565_style());
    /// # use kolibri_embedded_gui::toggle_button::ToggleButton;
    /// let mut state = false;
    /// let mut smartstateProvider = SmartstateProvider::<20>::new();
    ///
    /// loop {
    ///     // [...]
    ///     if ui.add(ToggleButton::new("Toggle Me", &mut state)).changed() {
    ///         // handle toggle
    ///     }
    ///     // or with smartstate:
    ///    if ui.add(ToggleButton::new("Toggle Me", &mut state).smartstate(smartstateProvider.nxt())).changed() {
    ///        // handle toggle
    ///    }
    ///
    /// }
    pub fn new(label: &'a str, active: &'a mut bool) -> ToggleButton<'a> {
        ToggleButton {
            label,
            active,
            smartstate: Container::empty(),
            min_width: None,
            corner_radius: None,
        }
    }

    /// Attaches a [Smartstate] to the toggle button for incremental redrawing.
    ///
    /// Smartstates enable efficient rendering by tracking the button's visual state
    /// and only redrawing when necessary.
    ///
    /// Returns self for method chaining.
    pub fn smartstate(mut self, smartstate: &'a mut Smartstate) -> Self {
        self.smartstate.set(smartstate);
        self
    }

    /// provides a minimum width for the widget
    ///
    /// if the width calculated from the contents plus padding plus border are
    /// less than the provided minimum width the width of the widget will be increased
    pub fn with_min_width(mut self, width: u32) -> Self {
        self.min_width = Some(width);
        self
    }

    /// Sets a custom corner radius for the toggle button.
    ///
    /// If not specified, the button will use the corner radius from the UI style.
    ///
    /// # Arguments
    /// * `radius` - The corner radius in pixels
    ///
    /// # Returns
    /// Self with the specified corner radius
    pub fn with_radius(mut self, radius: u32) -> Self {
        self.corner_radius = Some(radius);
        self
    }
}

impl Widget for ToggleButton<'_> {
    fn draw<DRAW: DrawTarget<Color = COL>, COL: PixelColor>(
        &mut self,
        ui: &mut Ui<DRAW, COL>,
    ) -> GuiResult<Response> {
        // Prepare text
        let font = ui.style().default_font;
        let mut text = Text::new(
            self.label,
            Point::zero(),
            MonoTextStyle::new(&font, ui.style().text_color),
        );

        // Determine size
        let text_bounds = text.bounding_box();
        let padding = ui.style().spacing.button_padding;
        let border = ui.style().border_width;
        let height = ui.style().default_widget_height;

        let size = Size::new(
            max(
                text_bounds.size.width + 2 * padding.width + 2 * border,
                self.min_width.unwrap_or(0),
            ),
            max(
                text_bounds.size.height + 2 * padding.height + 2 * border,
                height,
            ),
        );

        // Allocate space
        let iresponse = ui.allocate_space(size)?;

        // Position text in centre
        text.translate_mut(
            iresponse.area.top_left
                + Point::new(
                    (iresponse.area.size.width / 2) as i32,
                    (iresponse.area.size.height / 2) as i32,
                ),
        );
        text.text_style.baseline = Baseline::Middle;
        text.text_style.alignment = Alignment::Center;

        // Handle interaction
        let mut changed = false;
        if let Interaction::Release(_) = iresponse.interaction {
            *self.active = !*self.active;
            changed = true;
        }

        // Determine styles based on state and interaction
        let prevstate = self.smartstate.clone_inner();

        // Determine widget style
        let style = match (*self.active, iresponse.interaction) {
            (true, Interaction::Click(_) | Interaction::Drag(_) | Interaction::Release(_)) => {
                self.smartstate
                    .modify(|s| s.set_state_hashed(&[3, self.min_width.unwrap_or(u32::MAX), 1]));
                PrimitiveStyleBuilder::new()
                    .stroke_color(ui.style().highlight_border_color)
                    .stroke_width(ui.style().highlight_border_width)
                    .fill_color(ui.style().primary_color)
                    .build()
            }
            (true, Interaction::Hover(_)) => {
                self.smartstate
                    .modify(|s| s.set_state_hashed(&[2, self.min_width.unwrap_or(u32::MAX), 1]));
                PrimitiveStyleBuilder::new()
                    .stroke_color(ui.style().highlight_border_color)
                    .stroke_width(ui.style().highlight_border_width)
                    .fill_color(ui.style().primary_color)
                    .build()
            }
            (true, _) => {
                self.smartstate
                    .modify(|s| s.set_state_hashed(&[1, self.min_width.unwrap_or(u32::MAX), 1]));
                PrimitiveStyleBuilder::new()
                    .stroke_color(ui.style().border_color)
                    .stroke_width(ui.style().border_width)
                    .fill_color(ui.style().primary_color)
                    .build()
            }
            (false, Interaction::Click(_) | Interaction::Drag(_) | Interaction::Release(_)) => {
                self.smartstate
                    .modify(|s| s.set_state_hashed(&[3, self.min_width.unwrap_or(u32::MAX), 0]));
                PrimitiveStyleBuilder::new()
                    .stroke_color(ui.style().highlight_border_color)
                    .stroke_width(ui.style().highlight_border_width)
                    .fill_color(ui.style().primary_color)
                    .build()
            }
            (false, Interaction::Hover(_)) => {
                self.smartstate
                    .modify(|s| s.set_state_hashed(&[2, self.min_width.unwrap_or(u32::MAX), 0]));
                PrimitiveStyleBuilder::new()
                    .stroke_color(ui.style().highlight_border_color)
                    .stroke_width(ui.style().highlight_border_width)
                    .fill_color(ui.style().highlight_item_background_color)
                    .build()
            }
            (false, _) => {
                self.smartstate
                    .modify(|s| s.set_state_hashed(&[1, self.min_width.unwrap_or(u32::MAX), 0]));
                PrimitiveStyleBuilder::new()
                    .stroke_color(ui.style().border_color)
                    .stroke_width(ui.style().border_width)
                    .fill_color(ui.style().item_background_color)
                    .build()
            }
        };

        let redraw = !self.smartstate.eq_option(&prevstate) || changed;

        if redraw {
            ui.start_drawing(&iresponse.area);

            let corner_radius = self.corner_radius.unwrap_or(ui.style().corner_radius);
            let rounded_rect = RoundedRectangle::with_equal_corners(
                Rectangle::new(iresponse.area.top_left, iresponse.area.size),
                Size::new(corner_radius, corner_radius),
            );
            ui.draw(&rounded_rect.into_styled(style))
                .map_err(|_| GuiError::DrawError(Some("Couldn't draw ToggleButton")))?;
            ui.draw(&text)
                .map_err(|_| GuiError::DrawError(Some("Couldn't draw ToggleButton label")))?;

            ui.finalize()?;
        }

        let click = matches!(iresponse.interaction, Interaction::Release(_));
        let down = matches!(
            iresponse.interaction,
            Interaction::Click(_) | Interaction::Drag(_)
        );

        Ok(Response::new(iresponse)
            .set_clicked(click)
            .set_down(down)
            .set_changed(changed))
    }
}
