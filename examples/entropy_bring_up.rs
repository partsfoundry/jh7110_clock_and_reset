//! Brings the TRNG up through a register file in memory standing in for the STG window, prints
//! each access the walk makes, then takes it down again. Run it with
//! `cargo run --example entropy_bring_up`.

use jh7110_clock_and_reset::{
    ENTROPY_BRING_UP, ENTROPY_TEAR_DOWN, RegisterAccess, SYSTEM_TOP_GROUP, SystemTopGroup,
    bring_up, tear_down,
};

/// The STG window as 64 words in memory. Its reset status word follows its assert word: a line
/// whose assert bit is clear reads released, as a set status bit.
struct Memory {
    words: [u32; 64],
}

impl RegisterAccess<SystemTopGroup> for Memory {
    fn read(&mut self, offset: u32) -> u32 {
        let value = self.words[offset as usize / 4];
        println!("read  {offset:#05x} -> {value:#010x}");
        value
    }

    fn write(&mut self, offset: u32, value: u32) {
        println!("write {offset:#05x} <- {value:#010x}");
        self.words[offset as usize / 4] = value;
        if offset == SYSTEM_TOP_GROUP.reset_assert_offset() {
            self.words[SYSTEM_TOP_GROUP.reset_status_offset() as usize / 4] = !value;
        }
    }
}

fn main() -> Result<(), jh7110_clock_and_reset::BringUpError> {
    let mut window = Memory { words: [0; 64] };
    // Every line held in reset, as the chip leaves them.
    window.words[SYSTEM_TOP_GROUP.reset_assert_offset() as usize / 4] = u32::MAX;

    let done = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1000)?;
    println!(
        "{} steps taken; the TRNG was {}up before the walk",
        done.steps_taken(),
        if done.was_already_up() { "" } else { "not " }
    );
    assert_eq!(window.words[0x3c / 4], 1 << 31);
    assert_eq!(window.words[0x40 / 4], 1 << 31);

    let down = tear_down(&SYSTEM_TOP_GROUP, ENTROPY_TEAR_DOWN, &mut window, 1000)?;
    println!(
        "{} steps taken; the TRNG was {}down before the tear-down",
        down.steps_taken(),
        if down.was_already_down() { "" } else { "not " }
    );
    assert_eq!(window.words[0x3c / 4], 0);
    assert_eq!(window.words[0x40 / 4], 0);
    Ok(())
}
