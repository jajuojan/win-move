use crate::common::{
    calculation::calculate_window_rect::calculate_window_rect, hotkey_action::HotKeyAction,
    structs::WindowPosition, traits::Window,
};

pub fn implement_move_action_on_window(foreground_window: Box<dyn Window>, action: HotKeyAction) {
    let monitor_rect = foreground_window.get_current_monitor().get_size();
    let window_margin = foreground_window.get_margin();
    let target_rect = calculate_window_rect(&monitor_rect, &window_margin, action);
    log::debug!(
        "{action:?}: work area={monitor_rect:?}, margins={window_margin:?}, target={:?}",
        WindowPosition::from(&target_rect)
    );
    foreground_window.disable_snapping();
    foreground_window.move_window(&target_rect)
}
