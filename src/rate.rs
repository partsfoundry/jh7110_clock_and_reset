//! **The rate of any clock the three domains carry**, computed from the clock words a caller reads
//! and the rates the board supplies.
//!
//! A clock's word holds an enable bit, a parent choice in a multiplexer field and a divider field
//! (\[trm-sys-crg\], \[trm-stg-crg\], \[trm-aon-crg\]). [`clock_hertz`] follows those fields from the
//! clock asked for to the phase-locked loop (PLL), the oscillator or a board clock that ends its
//! chain, and divides by each one-based divider on the way back.
//!
//! [`SYSTEM_CLOCK_TREE`], [`SYSTEM_TOP_GROUP_CLOCK_TREE`] and [`ALWAYS_ON_CLOCK_TREE`] give every
//! clock of their domain, at its number in that domain's bindings: its parents in multiplexer
//! order, the multiplexer's width and the divider's width. They transcribe Linux's
//! `clk-starfive-jh7110-sys.c`, `-stg.c` and `-aon.c` at v6.12, commit
//! `adc218676eef25575469234709c2d87185ca223a` (\[linux-sys\], \[linux-stg\], \[linux-aon\]); FreeBSD's
//! `jh7110_clk_sys.c`, `-stg.c` and `-aon.c` at `f5f924ebd309` name the same parents and widths
//! (\[freebsd-sys\], \[freebsd-stg\], \[freebsd-aon\]), and the vendor U-Boot at `1ae835c25e3d`
//! registers the same chain for the clocks it keeps (\[vendor-clk-driver\]).
//!
//! A field that reads zero is a divider of one. Every divider field is one-based, and a zero is a
//! value the field never means; a firmware that left one is a fact the caller's print should carry
//! rather than a division by zero.
//!
//! [trm-sys-crg]: https://doc-en.rvspace.org/JH7110/TRM/JH7110_TRM/sys_crg.html
//! [trm-stg-crg]: https://doc-en.rvspace.org/JH7110/TRM/JH7110_TRM/stg_crg.html
//! [trm-aon-crg]: https://doc-en.rvspace.org/JH7110/TRM/JH7110_TRM/aon_crg.html
//! [linux-sys]: https://github.com/torvalds/linux/blob/adc218676eef25575469234709c2d87185ca223a/drivers/clk/starfive/clk-starfive-jh7110-sys.c
//! [linux-stg]: https://github.com/torvalds/linux/blob/adc218676eef25575469234709c2d87185ca223a/drivers/clk/starfive/clk-starfive-jh7110-stg.c
//! [linux-aon]: https://github.com/torvalds/linux/blob/adc218676eef25575469234709c2d87185ca223a/drivers/clk/starfive/clk-starfive-jh7110-aon.c
//! [freebsd-sys]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/dev/clk/starfive/jh7110_clk_sys.c
//! [freebsd-stg]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/dev/clk/starfive/jh7110_clk_stg.c
//! [freebsd-aon]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/dev/clk/starfive/jh7110_clk_aon.c
//! [vendor-clk-driver]: https://github.com/starfive-tech/u-boot/blob/1ae835c25e3d8b7bc3c8981fb720f030c1892d57/drivers/clk/starfive/clk-jh7110.c

use super::*;

/// **A clock in one of the three domains' rate trees**, or a root a chain ends at.
///
/// The numeric variants carry a clock's number in its domain's bindings, the same number
/// [`ClockId::new`] takes. [`RateClock::system`], [`RateClock::system_top_group`] and
/// [`RateClock::always_on`] make one from a typed clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RateClock {
    /// A clock of the SYS domain.
    System(u32),
    /// A clock of the STG (System-Top-Group) domain.
    SystemTopGroup(u32),
    /// A clock of the always-on (`AON`) domain.
    AlwaysOn(u32),
    /// The oscillator the board wires to the chip, 24 megahertz (MHz) on a VisionFive 2.
    Oscillator,
    /// A phase-locked loop's output, by the loop's number: 0, 1 or 2.
    PhaseLockedLoop(u8),
    /// A clock the board supplies, not one of the chip's registers.
    Board(BoardClock),
}

impl RateClock {
    /// **The rate-tree clock for `clock`**, a clock of the SYS domain.
    #[must_use]
    pub const fn system(clock: ClockId<System>) -> Self {
        RateClock::System(clock.index())
    }

    /// **The rate-tree clock for `clock`**, a clock of the STG domain.
    #[must_use]
    pub const fn system_top_group(clock: ClockId<SystemTopGroup>) -> Self {
        RateClock::SystemTopGroup(clock.index())
    }

    /// **The rate-tree clock for `clock`**, a clock of the always-on domain.
    #[must_use]
    pub const fn always_on(clock: ClockId<AlwaysOn>) -> Self {
        RateClock::AlwaysOn(clock.index())
    }
}

/// **A clock the board supplies** to a chain that leaves the chip's registers.
///
/// The variant names follow the external clock names at the end of Linux's domain driver, with
/// the words spelled out. The table names them where a SYS, STG or `AON` clock takes one as a
/// parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[repr(usize)]
pub enum BoardClock {
    /// `gmac0_rmii_refin`: the Ethernet port 0 reduced media-independent interface (RMII)
    /// reference input.
    Gmac0ReducedMediaIndependentInterfaceReference = 0,
    /// `gmac0_rgmii_rxin`: Ethernet port 0's reduced gigabit media-independent interface (RGMII)
    /// receive input.
    Gmac0ReducedGigabitMediaIndependentInterfaceReceive = 1,
    /// `gmac1_rmii_refin`: Ethernet port 1's RMII reference input.
    Gmac1ReducedMediaIndependentInterfaceReference = 2,
    /// `gmac1_rgmii_rxin`: Ethernet port 1's RGMII receive input.
    Gmac1ReducedGigabitMediaIndependentInterfaceReceive = 3,
    /// `i2stx_bclk_ext`: the serial audio transmit bit clock from the board.
    SerialAudioTransmitBitClockExternal = 4,
    /// `i2stx_lrck_ext`: the serial audio transmit left-right clock from the board.
    SerialAudioTransmitLeftRightClockExternal = 5,
    /// `i2srx_bclk_ext`: the serial audio receive bit clock from the board.
    SerialAudioReceiveBitClockExternal = 6,
    /// `i2srx_lrck_ext`: the serial audio receive left-right clock from the board.
    SerialAudioReceiveLeftRightClockExternal = 7,
    /// `tdm_ext`: the time-division multiplexing (TDM) clock from the board.
    TimeDivisionMultiplexExternal = 8,
    /// `mclk_ext`: the audio master clock from the board.
    MasterClockExternal = 9,
    /// `rtc_osc`: the real-time clock (RTC) oscillator, usually 32,768 hertz.
    RealTimeClockOscillator = 10,
}

impl BoardClock {
    /// The number of board clocks the table can name, for sizing [`ClockSourceRates::board_hertz`].
    pub const COUNT: usize = 11;
}

/// **One clock's place in its domain's rate tree**.
///
/// A domain's table holds one definition per clock number, so the entry's position is the clock's
/// number and the struct does not repeat it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockDefinition {
    /// The name Linux's driver gives the clock (`cpu_root`), for a reader checking the table
    /// against that driver.
    pub name: &'static str,
    /// The clock's inputs in multiplexer order, padded with copies of the first past
    /// [`ClockDefinition::parent_count`]. A clock with no multiplexer has one entry.
    pub parents: [RateClock; 4],
    /// How many of [`ClockDefinition::parents`] this clock has.
    pub parent_count: u8,
    /// The width in bits of the parent-choice field. Zero when the clock has no multiplexer.
    pub multiplexer_width: u8,
    /// The width in bits of the divider field. Zero when the clock has no divider.
    pub divider_width: u8,
}

/// **The clock words a caller read**, one slice per domain, indexed by the clock's number.
///
/// A slice shorter than the clocks a chain visits reads a word outside it as zero, which is a
/// divider of one. A caller that reads only the words on one chain can pass that much of each
/// domain, and a caller that maps a whole window can pass it whole.
#[derive(Debug, Clone, Copy)]
pub struct ClockWords<'a> {
    system: &'a [u32],
    system_top_group: &'a [u32],
    always_on: &'a [u32],
}

impl<'a> ClockWords<'a> {
    /// **The words read from the three windows**: SYS, then STG, then `AON`, each indexed by clock
    /// number.
    #[must_use]
    pub const fn new(system: &'a [u32], system_top_group: &'a [u32], always_on: &'a [u32]) -> Self {
        ClockWords {
            system,
            system_top_group,
            always_on,
        }
    }

    /// **The word at `clock`'s number**, or zero for a clock with no register in the slices or for
    /// a root.
    #[must_use]
    pub const fn word(&self, clock: RateClock) -> u32 {
        let index = match clock {
            RateClock::System(index) => index,
            RateClock::SystemTopGroup(index) => index,
            RateClock::AlwaysOn(index) => index,
            _ => return 0,
        };
        let words = match clock {
            RateClock::System(_) => self.system,
            RateClock::SystemTopGroup(_) => self.system_top_group,
            _ => self.always_on,
        };
        if (index as usize) < words.len() {
            words[index as usize]
        } else {
            0
        }
    }
}

/// **The rates a chain ends at**, which the board supplies: the oscillator, the three PLLs and the
/// board clocks.
///
/// A rate left at its default of zero makes every chain that ends at it read zero. Build one with
/// [`ClockSourceRates::new`] and assign the fields the board knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ClockSourceRates {
    /// The oscillator the board wires to the chip, 24 megahertz (MHz) on a VisionFive 2.
    pub oscillator_hertz: u64,
    /// Phase-locked loop 0's output.
    pub phase_locked_loop_0_hertz: u64,
    /// Phase-locked loop 1's output.
    pub phase_locked_loop_1_hertz: u64,
    /// Phase-locked loop 2's output.
    pub phase_locked_loop_2_hertz: u64,
    /// Every board clock, indexed by a [`BoardClock`]'s number. A board clock the caller does not
    /// know is zero.
    pub board_hertz: [u64; BoardClock::COUNT],
}

impl ClockSourceRates {
    /// **The supplied roots with only the oscillator set**; every PLL and board clock is zero.
    #[must_use]
    pub const fn new(oscillator_hertz: u64) -> Self {
        ClockSourceRates {
            oscillator_hertz,
            phase_locked_loop_0_hertz: 0,
            phase_locked_loop_1_hertz: 0,
            phase_locked_loop_2_hertz: 0,
            board_hertz: [0; BoardClock::COUNT],
        }
    }
}

/// **The longest parent chain in the three tables**, a bound that makes [`clock_hertz`] total even
/// if a caller's tables or words describe a cycle.
pub const MAXIMUM_RATE_CHAIN_ENTRIES: usize = 16;

/// **`clock`'s rate in hertz**, from the words read and the rates the board supplies.
///
/// The function selects the parent the clock's multiplexer field names, reads the clock's divider
/// field, and repeats until it reaches the oscillator, a PLL or a board clock. It then divides that
/// root rate by each divider from the root down. A divider field that reads zero divides by one.
/// A clock past its table, a multiplexer value with no input, or a chain longer than
/// [`MAXIMUM_RATE_CHAIN_ENTRIES`] answers zero. A clock's enable bit does not affect its rate.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{
///     ClockSourceRates, ClockWords, RateClock, SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0,
///     clock_hertz,
/// };
///
/// // The SYS chain at reset: the oscillator feeds `bus_root`, which divides by 1, then
/// // `axi_cfg0` divides by 3. Every other word is zero, a divider of one.
/// let mut system = [0u32; 8];
/// system[5] = 0; // `bus_root` selects the oscillator.
/// system[7] = 3; // `axi_cfg0`'s divider.
/// let words = ClockWords::new(&system, &[], &[]);
/// let rates = ClockSourceRates::new(24_000_000);
/// assert_eq!(
///     clock_hertz(
///         RateClock::system(SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0),
///         &words,
///         &rates,
///     ),
///     8_000_000,
/// );
/// ```
#[must_use]
pub const fn clock_hertz(
    clock: RateClock,
    words: &ClockWords<'_>,
    rates: &ClockSourceRates,
) -> u64 {
    if let Some(hertz) = root_hertz(clock, rates) {
        return hertz;
    }
    let mut dividers = [1u64; MAXIMUM_RATE_CHAIN_ENTRIES];
    let mut depth = 0;
    let mut clock = clock;
    loop {
        let Some(definition) = clock_definition(clock) else {
            return 0;
        };
        if depth == MAXIMUM_RATE_CHAIN_ENTRIES {
            return 0;
        }
        let word = words.word(clock);
        let Some(parent) = selected_parent(definition, word) else {
            return 0;
        };
        dividers[depth] = one_based_divider(word, definition.divider_width as u32);
        depth += 1;
        if let Some(hertz) = root_hertz(parent, rates) {
            let mut hertz = hertz;
            let mut index = depth;
            while index > 0 {
                index -= 1;
                hertz /= dividers[index];
            }
            return hertz;
        }
        clock = parent;
    }
}

/// **The definition at `clock`'s number**, or `None` for a root or a number past the table.
const fn clock_definition(clock: RateClock) -> Option<&'static ClockDefinition> {
    match clock {
        RateClock::System(index) => {
            if (index as usize) < SYSTEM_CLOCK_TREE.len() {
                Some(&SYSTEM_CLOCK_TREE[index as usize])
            } else {
                None
            }
        }
        RateClock::SystemTopGroup(index) => {
            if (index as usize) < SYSTEM_TOP_GROUP_CLOCK_TREE.len() {
                Some(&SYSTEM_TOP_GROUP_CLOCK_TREE[index as usize])
            } else {
                None
            }
        }
        RateClock::AlwaysOn(index) => {
            if (index as usize) < ALWAYS_ON_CLOCK_TREE.len() {
                Some(&ALWAYS_ON_CLOCK_TREE[index as usize])
            } else {
                None
            }
        }
        _ => None,
    }
}

/// **The parent `definition`'s word selects**, or `None` when the field names no input.
const fn selected_parent(definition: &ClockDefinition, word: u32) -> Option<RateClock> {
    let index = if definition.multiplexer_width == 0 {
        0
    } else {
        let width = definition.multiplexer_width;
        let mask = (1u32 << width) - 1;
        (word >> CLOCK_MUX_SHIFT) & mask
    };
    if index < definition.parent_count as u32 {
        Some(definition.parents[index as usize])
    } else {
        None
    }
}

/// **The rate `clock` supplies**, or `None` when it is a register clock rather than a root.
const fn root_hertz(clock: RateClock, rates: &ClockSourceRates) -> Option<u64> {
    match clock {
        RateClock::Oscillator => Some(rates.oscillator_hertz),
        RateClock::PhaseLockedLoop(0) => Some(rates.phase_locked_loop_0_hertz),
        RateClock::PhaseLockedLoop(1) => Some(rates.phase_locked_loop_1_hertz),
        RateClock::PhaseLockedLoop(2) => Some(rates.phase_locked_loop_2_hertz),
        RateClock::Board(board) => {
            let index = board as usize;
            if index < rates.board_hertz.len() {
                Some(rates.board_hertz[index])
            } else {
                None
            }
        }
        _ => None,
    }
}

/// One table entry: its Linux name, its parents in multiplexer order, the multiplexer's width and
/// the divider's width.
macro_rules! clock {
    ($name:literal, [$($parent:expr),*], $multiplexer_width:literal, $divider_width:literal) => {{
        let (parents, parent_count) = fill_parents([$($parent),*]);
        ClockDefinition {
            name: $name,
            parents,
            parent_count,
            multiplexer_width: $multiplexer_width,
            divider_width: $divider_width,
        }
    }};
}

/// **`parents` in a fixed array**, padded with its first entry, and how many it holds.
const fn fill_parents<const N: usize>(parents: [RateClock; N]) -> ([RateClock; 4], u8) {
    let mut filled = [RateClock::Oscillator; 4];
    let mut index = 0;
    while index < N && index < filled.len() {
        filled[index] = parents[index];
        index += 1;
    }
    (filled, N as u8)
}

/// **The SYS domain's rate tree**, one definition per clock number.
#[allow(clippy::large_const_arrays)] // `clock_hertz` is a `const fn`, which cannot read a static.
pub const SYSTEM_CLOCK_TREE: [ClockDefinition; 190] = [
    clock!(
        "cpu_root",
        [RateClock::Oscillator, RateClock::PhaseLockedLoop(0)],
        1,
        0
    ),
    clock!("cpu_core", [RateClock::System(0)], 0, 3),
    clock!("cpu_bus", [RateClock::System(1)], 0, 2),
    clock!(
        "gpu_root",
        [RateClock::PhaseLockedLoop(2), RateClock::PhaseLockedLoop(1)],
        1,
        0
    ),
    clock!(
        "perh_root",
        [RateClock::PhaseLockedLoop(0), RateClock::PhaseLockedLoop(2)],
        1,
        2
    ),
    clock!(
        "bus_root",
        [RateClock::Oscillator, RateClock::PhaseLockedLoop(2)],
        1,
        0
    ),
    clock!("nocstg_bus", [RateClock::System(5)], 0, 2),
    clock!("axi_cfg0", [RateClock::System(5)], 0, 2),
    clock!("stg_axiahb", [RateClock::System(7)], 0, 2),
    clock!("ahb0", [RateClock::System(8)], 0, 0),
    clock!("ahb1", [RateClock::System(8)], 0, 0),
    clock!("apb_bus", [RateClock::System(8)], 0, 4),
    clock!("apb0", [RateClock::System(11)], 0, 0),
    clock!("pll0_div2", [RateClock::PhaseLockedLoop(0)], 0, 2),
    clock!("pll1_div2", [RateClock::PhaseLockedLoop(1)], 0, 2),
    clock!("pll2_div2", [RateClock::PhaseLockedLoop(2)], 0, 2),
    clock!("audio_root", [RateClock::PhaseLockedLoop(2)], 0, 4),
    clock!("mclk_inner", [RateClock::System(16)], 0, 7),
    clock!(
        "mclk",
        [
            RateClock::System(17),
            RateClock::Board(BoardClock::MasterClockExternal)
        ],
        1,
        0
    ),
    clock!("mclk_out", [RateClock::System(17)], 0, 0),
    clock!(
        "isp_2x",
        [RateClock::PhaseLockedLoop(2), RateClock::PhaseLockedLoop(1)],
        1,
        4
    ),
    clock!("isp_axi", [RateClock::System(20)], 0, 3),
    clock!("gclk0", [RateClock::System(13)], 0, 6),
    clock!("gclk1", [RateClock::System(14)], 0, 6),
    clock!("gclk2", [RateClock::System(15)], 0, 6),
    clock!("core", [RateClock::System(1)], 0, 0),
    clock!("core1", [RateClock::System(1)], 0, 0),
    clock!("core2", [RateClock::System(1)], 0, 0),
    clock!("core3", [RateClock::System(1)], 0, 0),
    clock!("core4", [RateClock::System(1)], 0, 0),
    clock!("debug", [RateClock::System(2)], 0, 0),
    clock!("rtc_toggle", [RateClock::Oscillator], 0, 3),
    clock!("trace0", [RateClock::System(1)], 0, 0),
    clock!("trace1", [RateClock::System(1)], 0, 0),
    clock!("trace2", [RateClock::System(1)], 0, 0),
    clock!("trace3", [RateClock::System(1)], 0, 0),
    clock!("trace4", [RateClock::System(1)], 0, 0),
    clock!("trace_com", [RateClock::System(2)], 0, 0),
    clock!("noc_bus_cpu_axi", [RateClock::System(2)], 0, 0),
    clock!("noc_bus_axicfg0_axi", [RateClock::System(7)], 0, 0),
    clock!("osc_div2", [RateClock::Oscillator], 0, 2),
    clock!("pll1_div4", [RateClock::System(14)], 0, 2),
    clock!("pll1_div8", [RateClock::System(41)], 0, 2),
    clock!(
        "ddr_bus",
        [
            RateClock::System(40),
            RateClock::System(14),
            RateClock::System(41),
            RateClock::System(42)
        ],
        2,
        0
    ),
    clock!("ddr_axi", [RateClock::System(43)], 0, 0),
    clock!("gpu_core", [RateClock::System(3)], 0, 3),
    clock!("gpu_core_clk", [RateClock::System(45)], 0, 0),
    clock!("gpu_sys_clk", [RateClock::System(21)], 0, 0),
    clock!("gpu_apb", [RateClock::System(11)], 0, 0),
    clock!("gpu_rtc_toggle", [RateClock::Oscillator], 0, 4),
    clock!("noc_bus_gpu_axi", [RateClock::System(45)], 0, 0),
    clock!("isp_top_core", [RateClock::System(20)], 0, 0),
    clock!("isp_top_axi", [RateClock::System(21)], 0, 0),
    clock!("noc_bus_isp_axi", [RateClock::System(21)], 0, 0),
    clock!("hifi4_core", [RateClock::System(5)], 0, 4),
    clock!("hifi4_axi", [RateClock::System(54)], 0, 2),
    clock!("axi_cfg1_main", [RateClock::System(21)], 0, 0),
    clock!("axi_cfg1_ahb", [RateClock::System(9)], 0, 0),
    clock!("vout_src", [RateClock::PhaseLockedLoop(2)], 0, 0),
    clock!("vout_axi", [RateClock::PhaseLockedLoop(2)], 0, 3),
    clock!("noc_bus_disp_axi", [RateClock::System(59)], 0, 0),
    clock!("vout_top_ahb", [RateClock::System(10)], 0, 0),
    clock!("vout_top_axi", [RateClock::System(59)], 0, 0),
    clock!("vout_top_hdmitx0_mclk", [RateClock::System(18)], 0, 0),
    clock!("vout_top_mipiphy_ref", [RateClock::Oscillator], 0, 2),
    clock!("jpegc_axi", [RateClock::PhaseLockedLoop(2)], 0, 5),
    clock!("codaj12_axi", [RateClock::System(65)], 0, 0),
    clock!("codaj12_core", [RateClock::PhaseLockedLoop(2)], 0, 5),
    clock!("codaj12_apb", [RateClock::System(11)], 0, 0),
    clock!("vdec_axi", [RateClock::System(5)], 0, 3),
    clock!("wave511_axi", [RateClock::System(69)], 0, 0),
    clock!("wave511_bpu", [RateClock::System(5)], 0, 3),
    clock!("wave511_vce", [RateClock::PhaseLockedLoop(0)], 0, 3),
    clock!("wave511_apb", [RateClock::System(11)], 0, 0),
    clock!("vdec_jpg", [RateClock::System(65)], 0, 0),
    clock!("vdec_main", [RateClock::System(69)], 0, 0),
    clock!("noc_bus_vdec_axi", [RateClock::System(69)], 0, 0),
    clock!("venc_axi", [RateClock::PhaseLockedLoop(2)], 0, 4),
    clock!("wave420l_axi", [RateClock::System(77)], 0, 0),
    clock!("wave420l_bpu", [RateClock::PhaseLockedLoop(2)], 0, 4),
    clock!("wave420l_vce", [RateClock::PhaseLockedLoop(2)], 0, 4),
    clock!("wave420l_apb", [RateClock::System(11)], 0, 0),
    clock!("noc_bus_venc_axi", [RateClock::System(77)], 0, 0),
    clock!("axi_cfg0_main_div", [RateClock::System(10)], 0, 0),
    clock!("axi_cfg0_main", [RateClock::System(7)], 0, 0),
    clock!("axi_cfg0_hifi4", [RateClock::System(55)], 0, 0),
    clock!("aximem2_axi", [RateClock::System(7)], 0, 0),
    clock!("qspi_ahb", [RateClock::System(10)], 0, 0),
    clock!("qspi_apb", [RateClock::System(11)], 0, 0),
    clock!("qspi_ref_src", [RateClock::PhaseLockedLoop(0)], 0, 5),
    clock!(
        "qspi_ref",
        [RateClock::Oscillator, RateClock::System(89)],
        1,
        0
    ),
    clock!("sdio0_ahb", [RateClock::System(9)], 0, 0),
    clock!("sdio1_ahb", [RateClock::System(9)], 0, 0),
    clock!("sdio0_sdcard", [RateClock::System(7)], 0, 4),
    clock!("sdio1_sdcard", [RateClock::System(7)], 0, 4),
    clock!("usb_125m", [RateClock::PhaseLockedLoop(0)], 0, 4),
    clock!("noc_bus_stg_axi", [RateClock::System(6)], 0, 0),
    clock!("gmac1_ahb", [RateClock::System(9)], 0, 0),
    clock!("gmac1_axi", [RateClock::System(8)], 0, 0),
    clock!("gmac_src", [RateClock::PhaseLockedLoop(0)], 0, 3),
    clock!("gmac1_gtxclk", [RateClock::PhaseLockedLoop(0)], 0, 4),
    clock!(
        "gmac1_rmii_rtx",
        [RateClock::Board(
            BoardClock::Gmac1ReducedMediaIndependentInterfaceReference
        )],
        0,
        5
    ),
    clock!("gmac1_ptp", [RateClock::System(99)], 0, 5),
    clock!(
        "gmac1_rx",
        [
            RateClock::Board(BoardClock::Gmac1ReducedGigabitMediaIndependentInterfaceReceive),
            RateClock::System(101)
        ],
        1,
        0
    ),
    clock!("gmac1_rx_inv", [RateClock::System(103)], 0, 0),
    clock!(
        "gmac1_tx",
        [RateClock::System(100), RateClock::System(101)],
        1,
        0
    ),
    clock!("gmac1_tx_inv", [RateClock::System(105)], 0, 0),
    clock!("gmac1_gtxc", [RateClock::System(100)], 0, 0),
    clock!("gmac0_gtxclk", [RateClock::PhaseLockedLoop(0)], 0, 4),
    clock!("gmac0_ptp", [RateClock::System(99)], 0, 5),
    clock!("gmac_phy", [RateClock::System(99)], 0, 5),
    clock!("gmac0_gtxc", [RateClock::System(108)], 0, 0),
    clock!("iomux_apb", [RateClock::System(11)], 0, 0),
    clock!("mailbox_apb", [RateClock::System(11)], 0, 0),
    clock!("int_ctrl_apb", [RateClock::System(11)], 0, 0),
    clock!("can0_apb", [RateClock::System(11)], 0, 0),
    clock!("can0_timer", [RateClock::Oscillator], 0, 5),
    clock!("can0_can", [RateClock::System(4)], 0, 6),
    clock!("can1_apb", [RateClock::System(11)], 0, 0),
    clock!("can1_timer", [RateClock::Oscillator], 0, 5),
    clock!("can1_can", [RateClock::System(4)], 0, 6),
    clock!("pwm_apb", [RateClock::System(11)], 0, 0),
    clock!("wdt_apb", [RateClock::System(11)], 0, 0),
    clock!("wdt_core", [RateClock::Oscillator], 0, 0),
    clock!("timer_apb", [RateClock::System(11)], 0, 0),
    clock!("timer0", [RateClock::Oscillator], 0, 0),
    clock!("timer1", [RateClock::Oscillator], 0, 0),
    clock!("timer2", [RateClock::Oscillator], 0, 0),
    clock!("timer3", [RateClock::Oscillator], 0, 0),
    clock!("temp_apb", [RateClock::System(11)], 0, 0),
    clock!("temp_core", [RateClock::Oscillator], 0, 5),
    clock!("spi0_apb", [RateClock::System(12)], 0, 0),
    clock!("spi1_apb", [RateClock::System(12)], 0, 0),
    clock!("spi2_apb", [RateClock::System(12)], 0, 0),
    clock!("spi3_apb", [RateClock::System(11)], 0, 0),
    clock!("spi4_apb", [RateClock::System(11)], 0, 0),
    clock!("spi5_apb", [RateClock::System(11)], 0, 0),
    clock!("spi6_apb", [RateClock::System(11)], 0, 0),
    clock!("i2c0_apb", [RateClock::System(12)], 0, 0),
    clock!("i2c1_apb", [RateClock::System(12)], 0, 0),
    clock!("i2c2_apb", [RateClock::System(12)], 0, 0),
    clock!("i2c3_apb", [RateClock::System(11)], 0, 0),
    clock!("i2c4_apb", [RateClock::System(11)], 0, 0),
    clock!("i2c5_apb", [RateClock::System(11)], 0, 0),
    clock!("i2c6_apb", [RateClock::System(11)], 0, 0),
    clock!("uart0_apb", [RateClock::System(12)], 0, 0),
    clock!("uart0_core", [RateClock::Oscillator], 0, 0),
    clock!("uart1_apb", [RateClock::System(12)], 0, 0),
    clock!("uart1_core", [RateClock::Oscillator], 0, 0),
    clock!("uart2_apb", [RateClock::System(12)], 0, 0),
    clock!("uart2_core", [RateClock::Oscillator], 0, 0),
    clock!("uart3_apb", [RateClock::System(12)], 0, 0),
    clock!("uart3_core", [RateClock::System(4)], 0, 4),
    clock!("uart4_apb", [RateClock::System(12)], 0, 0),
    clock!("uart4_core", [RateClock::System(4)], 0, 4),
    clock!("uart5_apb", [RateClock::System(12)], 0, 0),
    clock!("uart5_core", [RateClock::System(4)], 0, 4),
    clock!("pwmdac_apb", [RateClock::System(12)], 0, 0),
    clock!("pwmdac_core", [RateClock::System(16)], 0, 9),
    clock!("spdif_apb", [RateClock::System(12)], 0, 0),
    clock!("spdif_core", [RateClock::System(18)], 0, 0),
    clock!("i2stx0_apb", [RateClock::System(12)], 0, 0),
    clock!("i2stx0_bclk_mst", [RateClock::System(18)], 0, 6),
    clock!("i2stx0_bclk_mst_inv", [RateClock::System(162)], 0, 0),
    clock!(
        "i2stx0_lrck_mst",
        [RateClock::System(163), RateClock::System(162)],
        1,
        7
    ),
    clock!(
        "i2stx0_bclk",
        [
            RateClock::System(162),
            RateClock::Board(BoardClock::SerialAudioTransmitBitClockExternal)
        ],
        1,
        0
    ),
    clock!("i2stx0_bclk_inv", [RateClock::System(165)], 0, 0),
    clock!(
        "i2stx0_lrck",
        [
            RateClock::System(164),
            RateClock::Board(BoardClock::SerialAudioTransmitLeftRightClockExternal)
        ],
        1,
        0
    ),
    clock!("i2stx1_apb", [RateClock::System(12)], 0, 0),
    clock!("i2stx1_bclk_mst", [RateClock::System(18)], 0, 6),
    clock!("i2stx1_bclk_mst_inv", [RateClock::System(169)], 0, 0),
    clock!(
        "i2stx1_lrck_mst",
        [RateClock::System(170), RateClock::System(169)],
        1,
        7
    ),
    clock!(
        "i2stx1_bclk",
        [
            RateClock::System(169),
            RateClock::Board(BoardClock::SerialAudioTransmitBitClockExternal)
        ],
        1,
        0
    ),
    clock!("i2stx1_bclk_inv", [RateClock::System(172)], 0, 0),
    clock!(
        "i2stx1_lrck",
        [
            RateClock::System(171),
            RateClock::Board(BoardClock::SerialAudioTransmitLeftRightClockExternal)
        ],
        1,
        0
    ),
    clock!("i2srx_apb", [RateClock::System(12)], 0, 0),
    clock!("i2srx_bclk_mst", [RateClock::System(18)], 0, 6),
    clock!("i2srx_bclk_mst_inv", [RateClock::System(176)], 0, 0),
    clock!(
        "i2srx_lrck_mst",
        [RateClock::System(177), RateClock::System(176)],
        1,
        7
    ),
    clock!(
        "i2srx_bclk",
        [
            RateClock::System(176),
            RateClock::Board(BoardClock::SerialAudioReceiveBitClockExternal)
        ],
        1,
        0
    ),
    clock!("i2srx_bclk_inv", [RateClock::System(179)], 0, 0),
    clock!(
        "i2srx_lrck",
        [
            RateClock::System(178),
            RateClock::Board(BoardClock::SerialAudioReceiveLeftRightClockExternal)
        ],
        1,
        0
    ),
    clock!("pdm_dmic", [RateClock::System(18)], 0, 7),
    clock!("pdm_apb", [RateClock::System(12)], 0, 0),
    clock!("tdm_ahb", [RateClock::System(9)], 0, 0),
    clock!("tdm_apb", [RateClock::System(12)], 0, 0),
    clock!("tdm_internal", [RateClock::System(18)], 0, 7),
    clock!(
        "tdm_tdm",
        [
            RateClock::System(186),
            RateClock::Board(BoardClock::TimeDivisionMultiplexExternal)
        ],
        1,
        0
    ),
    clock!("tdm_tdm_inv", [RateClock::System(187)], 0, 0),
    clock!("jtag_certification_trng", [RateClock::Oscillator], 0, 3),
];

/// **The STG domain's rate tree**, one definition per clock number.
#[allow(clippy::large_const_arrays)] // `clock_hertz` is a `const fn`, which cannot read a static.
pub const SYSTEM_TOP_GROUP_CLOCK_TREE: [ClockDefinition; 29] = [
    clock!("hifi4_clk_core", [RateClock::System(54)], 0, 0),
    clock!("usb0_apb", [RateClock::System(11)], 0, 0),
    clock!("usb0_utmi_apb", [RateClock::System(11)], 0, 0),
    clock!("usb0_axi", [RateClock::System(8)], 0, 0),
    clock!("usb0_lpm", [RateClock::Oscillator], 0, 2),
    clock!("usb0_stb", [RateClock::Oscillator], 0, 3),
    clock!("usb0_app_125", [RateClock::System(95)], 0, 0),
    clock!("usb0_refclk", [RateClock::Oscillator], 0, 2),
    clock!("pcie0_axi_mst0", [RateClock::System(8)], 0, 0),
    clock!("pcie0_apb", [RateClock::System(11)], 0, 0),
    clock!("pcie0_tl", [RateClock::System(8)], 0, 0),
    clock!("pcie1_axi_mst0", [RateClock::System(8)], 0, 0),
    clock!("pcie1_apb", [RateClock::System(11)], 0, 0),
    clock!("pcie1_tl", [RateClock::System(8)], 0, 0),
    clock!("pcie_slv_main", [RateClock::System(8)], 0, 0),
    clock!("sec_ahb", [RateClock::System(8)], 0, 0),
    clock!("sec_misc_ahb", [RateClock::System(8)], 0, 0),
    clock!("mtrx_grp0_main", [RateClock::System(2)], 0, 0),
    clock!("mtrx_grp0_bus", [RateClock::System(6)], 0, 0),
    clock!("mtrx_grp0_stg", [RateClock::System(8)], 0, 0),
    clock!("mtrx_grp1_main", [RateClock::System(2)], 0, 0),
    clock!("mtrx_grp1_bus", [RateClock::System(6)], 0, 0),
    clock!("mtrx_grp1_stg", [RateClock::System(8)], 0, 0),
    clock!("mtrx_grp1_hifi", [RateClock::System(55)], 0, 0),
    clock!("e2_rtc", [RateClock::Oscillator], 0, 5),
    clock!("e2_core", [RateClock::System(8)], 0, 0),
    clock!("e2_dbg", [RateClock::System(8)], 0, 0),
    clock!("dma1p_axi", [RateClock::System(8)], 0, 0),
    clock!("dma1p_ahb", [RateClock::System(8)], 0, 0),
];

/// **The always-on (`AON`) domain's rate tree**, one definition per clock number.
#[allow(clippy::large_const_arrays)] // `clock_hertz` is a `const fn`, which cannot read a static.
pub const ALWAYS_ON_CLOCK_TREE: [ClockDefinition; 14] = [
    clock!("osc_div4", [RateClock::Oscillator], 0, 3),
    clock!(
        "apb_func",
        [RateClock::AlwaysOn(0), RateClock::Oscillator],
        1,
        0
    ),
    clock!("gmac0_ahb", [RateClock::System(8)], 0, 0),
    clock!("gmac0_axi", [RateClock::System(8)], 0, 0),
    clock!(
        "gmac0_rmii_rtx",
        [RateClock::Board(
            BoardClock::Gmac0ReducedMediaIndependentInterfaceReference
        )],
        0,
        5
    ),
    clock!(
        "gmac0_tx",
        [RateClock::System(108), RateClock::AlwaysOn(4)],
        1,
        0
    ),
    clock!("gmac0_tx_inv", [RateClock::AlwaysOn(5)], 0, 0),
    clock!(
        "gmac0_rx",
        [
            RateClock::Board(BoardClock::Gmac0ReducedGigabitMediaIndependentInterfaceReceive),
            RateClock::AlwaysOn(4)
        ],
        1,
        0
    ),
    clock!("gmac0_rx_inv", [RateClock::AlwaysOn(7)], 0, 0),
    clock!("otpc_apb", [RateClock::System(11)], 0, 0),
    clock!("rtc_apb", [RateClock::System(11)], 0, 0),
    clock!("rtc_internal", [RateClock::Oscillator], 0, 10),
    clock!(
        "rtc_32k",
        [
            RateClock::Board(BoardClock::RealTimeClockOscillator),
            RateClock::AlwaysOn(11)
        ],
        1,
        0
    ),
    clock!("rtc_cal", [RateClock::Oscillator], 0, 0),
];
