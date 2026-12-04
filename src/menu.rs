use crate::cube::Cube;
use crate::games::{MODES, Mode};

pub fn select_mode(cube: &mut Cube) -> Option<Mode> {
    defmt::info!("Entering menu:");
    for (button, mode) in cube.buttons.iter().zip(MODES.iter()) {
        defmt::info!("  press {} for {}", button.color, mode);
    }
    cube.wait_release();
    cube.all_leds(true);

    let Some(idx) = cube.wait_press_timeout(20_000) else {
        cube.all_leds(false);
        return None; // 20 sec niks ingedrukt
    };

    defmt::info!("button {:?} is pressed", idx);
    cube.all_leds(false);
    cube.buttons[idx].turn_led_on();
    cube.buttons[idx].make_sound(&mut cube.buzzer, &cube.delay);
    cube.buttons[idx].turn_led_off();
    Some(MODES[idx])
}
