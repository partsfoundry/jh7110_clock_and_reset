//! Where a domain's registers are: the register windows, their spellings and their locations.

use crate::*;

/// **Which window a word lives in**: one of the three clock and reset domains a device draws on,
/// or the SYS syscon, whose PLL words a rate needs.
///
/// The name is easily confused with [`RegisterAccess<D>`], which ties one window to one domain
/// at compile time; this enum picks a window at run time for the device table's [`Registers`].
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::WindowName;
///
/// let window = WindowName::System;
/// assert_eq!(window, WindowName::System);
/// ```
///
/// Name: ratified 2026-12-23 (calef, `nifeos/record#782`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WindowName {
    /// The STG domain, [`SYSTEM_TOP_GROUP`].
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    SystemTopGroup,
    /// The SYS domain, [`SYSTEM`].
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    System,
    /// The always-on domain, [`ALWAYS_ON`].
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    AlwaysOn,
    /// The SYS syscon, read for PLL2's rate and never written.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    SystemController,
}

/// **The bytes of each window a caller touches**, counted from the window's base: every clock word
/// and every reset word of [`SYSTEM_TOP_GROUP`], [`SYSTEM`] and [`ALWAYS_ON`], and the syscon's
/// PLL2 words, lie in the window's first 4 KiB page, so a caller needs one page of each.
///
/// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
pub const WINDOW_USED_BYTES: u32 = 0x1000;

/// The byte past a domain's last clock or reset word.
#[allow(
    dead_code,
    reason = "used by the compile-time checks and the moved tests, which a non-test build does not count as a use"
)]
pub(crate) const fn domain_end<D>(domain: &Domain<D>) -> u32 {
    let clocks = 4 * domain.clock_count();
    let reset_words = 4 * domain.reset_count().div_ceil(32);
    let assert_end = domain.reset_assert_offset() + reset_words;
    let status_end = domain.reset_status_offset() + reset_words;
    let resets = if assert_end > status_end {
        assert_end
    } else {
        status_end
    };
    if clocks > resets { clocks } else { resets }
}

// A block body, so the assertions are statements: Kani's own `assert!` ends in a semicolon, which
// rustc phases out in expression position.
const _: () = {
    assert!(domain_end(&SYSTEM_TOP_GROUP) <= WINDOW_USED_BYTES);
    assert!(domain_end(&SYSTEM) <= WINDOW_USED_BYTES);
    assert!(domain_end(&ALWAYS_ON) <= WINDOW_USED_BYTES);
};

/// **Where the domain `D`'s registers are**, as [`RegisterWindow::locate`] read from a tree or as
/// [`RegisterWindow::fallback`] gives it. Only a window of `D` makes one, and nothing changes it
/// after, so [`Domain::clock_physical_address`] and [`Domain::reset_bit_physical_addresses`] add an
/// offset to a base of the same domain.
///
/// # Examples
///
/// The always-on window's location is not an STG location:
///
/// ```compile_fail,E0308
/// use jh7110_clock_and_reset::{SystemTopGroup, WindowLocation, ALWAYS_ON_WINDOW};
///
/// let location: WindowLocation<SystemTopGroup> = ALWAYS_ON_WINDOW.fallback();
/// ```
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
pub struct WindowLocation<D> {
    pub(crate) base_physical_address: u64,
    pub(crate) size_bytes: u64,
    pub(crate) from_tree: bool,
    pub(crate) compatible: Option<&'static [u8]>,
    pub(crate) domain: PhantomData<fn() -> D>,
}

impl<D> WindowLocation<D> {
    /// Physical base of the register window.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn base_physical_address(&self) -> u64 {
        self.base_physical_address
    }

    /// Its size in bytes.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn size_bytes(&self) -> u64 {
        self.size_bytes
    }

    /// **True when the device tree said so, false when this is the window's constant.** The one
    /// answer a caller's log must carry: a base that came from a constant is a base nobody on
    /// that machine confirmed, and a reader three months later cannot re-derive which it was.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn is_from_tree(&self) -> bool {
        self.from_tree
    }

    /// Which `compatible` string matched, or `None` when nothing did and the constant was used.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn compatible(&self) -> Option<&'static [u8]> {
        self.compatible
    }

    /// The physical address of the register word at `offset`, or `None` when the word does not
    /// lie whole inside the window, runs past the last address, or is not word-aligned.
    pub(crate) const fn word_physical_address(&self, offset: u32) -> Option<u64> {
        // Neither sum can overflow: `offset` is a `u32`, widened first.
        let offset = offset as u64;
        if offset + WORD_BYTES as u64 > self.size_bytes {
            return None;
        }
        let Some(physical_address) = self.base_physical_address.checked_add(offset) else {
            return None;
        };
        // An aligned word also ends at or before the last address.
        if !physical_address.is_multiple_of(WORD_BYTES as u64) {
            return None;
        }
        Some(physical_address)
    }
}

impl<D> Clone for WindowLocation<D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D> Copy for WindowLocation<D> {}

impl<D> PartialEq for WindowLocation<D> {
    fn eq(&self, other: &Self) -> bool {
        (
            self.base_physical_address,
            self.size_bytes,
            self.from_tree,
            self.compatible,
        ) == (
            other.base_physical_address,
            other.size_bytes,
            other.from_tree,
            other.compatible,
        )
    }
}

impl<D> Eq for WindowLocation<D> {}

impl<D> core::fmt::Debug for WindowLocation<D> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("WindowLocation")
            .field("base_physical_address", &self.base_physical_address)
            .field("size_bytes", &self.size_bytes)
            .field("from_tree", &self.from_tree)
            .field("compatible", &self.compatible)
            .finish()
    }
}

/// **STG clock and reset generator (CRG)**, the device tree's `stgcrg` node (\[dts\]):
/// the upstream tree's dedicated STG clock-and-reset controller node.
///
/// The vendor string is `starfive,jh7110-stgcrg`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "clock and reset generator")]
pub const COMPATIBLE_SYSTEM_TOP_GROUP_CLOCK_AND_RESET_GENERATOR: &[u8] = b"starfive,jh7110-stgcrg";

/// **Vendor clock generator** (the `clkgen` node, \[vendor-dts\]): the vendor U-Boot's single
/// clock controller covering sys, stg and aon. This is the one the firmware of a VisionFive 2 actually
/// serves, if it serves either.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "clock generator")]
pub const COMPATIBLE_VENDOR_CLOCK_GENERATOR: &[u8] = b"starfive,jh7110-clkgen";

/// **Vendor reset generator** (the `rstgen` node, \[vendor-dts\]): the vendor U-Boot's separate
/// reset controller, whose `reg` list covers every window. Tried last: it names the same
/// address as the clkgen node, so it is only reached by a tree that carries one and not the other.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "reset generator")]
pub const COMPATIBLE_VENDOR_RESET_GENERATOR: &[u8] = b"starfive,jh7110-reset";

/// **ISP clock and reset generator (CRG)**, the device tree's `ispcrg` node (\[dts\]):
/// the upstream tree's dedicated image signal processor clock-and-reset controller node,
/// `ispcrg: clock-controller@19810000`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "clock and reset generator")]
#[doc(alias = "image signal processor")]
pub const COMPATIBLE_IMAGE_SIGNAL_PROCESSOR_CLOCK_AND_RESET_GENERATOR: &[u8] =
    b"starfive,jh7110-ispcrg";

/// **Vendor ISP clock generator** (the `clkisp` node, \[vendor-dts\]): the vendor U-Boot's clock
/// controller for the image signal processor domain, whose single window `reg-names` calls `isp`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "clock generator")]
#[doc(alias = "image signal processor")]
pub const COMPATIBLE_VENDOR_IMAGE_SIGNAL_PROCESSOR_CLOCK_GENERATOR: &[u8] =
    b"starfive,jh7110-clk-isp";

/// The `reg-names` entries naming the ISP window, in each vendor node's own spelling (`"isp"` in
/// `clkisp`, `"ispcrg"` in `rstgen`; \[vendor-dts\]).
const VENDOR_CLOCK_GENERATOR_IMAGE_SIGNAL_PROCESSOR_NAME: &[u8] = b"isp";
const VENDOR_RESET_GENERATOR_IMAGE_SIGNAL_PROCESSOR_NAME: &[u8] = b"ispcrg";

/// **VOUT clock and reset generator (CRG)**, the device tree's `voutcrg` node (\[dts\]):
/// the upstream tree's dedicated video output clock-and-reset controller node,
/// `voutcrg: clock-controller@295c0000`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "clock and reset generator")]
#[doc(alias = "video output")]
pub const COMPATIBLE_VIDEO_OUTPUT_CLOCK_AND_RESET_GENERATOR: &[u8] = b"starfive,jh7110-voutcrg";

/// **Vendor VOUT clock generator** (the `clkvout` node, \[vendor-dts\]): the vendor U-Boot's
/// clock controller for the video output domain, whose single window `reg-names` calls `vout`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "clock generator")]
#[doc(alias = "video output")]
pub const COMPATIBLE_VENDOR_VIDEO_OUTPUT_CLOCK_GENERATOR: &[u8] = b"starfive,jh7110-clk-vout";

/// The `reg-names` entries naming the VOUT window, in each vendor node's own spelling (`"vout"`
/// in `clkvout`, `"voutcrg"` in `rstgen`; \[vendor-dts\]).
const VENDOR_CLOCK_GENERATOR_VIDEO_OUTPUT_NAME: &[u8] = b"vout";
const VENDOR_RESET_GENERATOR_VIDEO_OUTPUT_NAME: &[u8] = b"voutcrg";

/// The `reg-names` entry naming the STG window, in each vendor node's own spelling
/// (`"stg"` in `clkgen`, `"stgcrg"` in `rstgen`; \[vendor-dts\]).
const VENDOR_CLOCK_GENERATOR_SYSTEM_TOP_GROUP_NAME: &[u8] = b"stg";
const VENDOR_RESET_GENERATOR_SYSTEM_TOP_GROUP_NAME: &[u8] = b"stgcrg";

/// **SYS clock and reset generator (CRG)**, the device tree's `syscrg` node (\[dts\]):
/// the upstream tree's dedicated SYS clock-and-reset controller node, `syscrg: clock-controller@13020000`.
///
/// The vendor string is `starfive,jh7110-syscrg`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "clock and reset generator")]
pub const COMPATIBLE_SYSTEM_CLOCK_AND_RESET_GENERATOR: &[u8] = b"starfive,jh7110-syscrg";

/// The `reg-names` entry naming the SYS window, in each vendor node's own spelling (`"sys"` in
/// `clkgen`, `"syscrg"` in `rstgen`; \[vendor-dts\]). Window 0 in both today, found by name anyway
/// for the reason [`RegisterWindow`] gives.
const VENDOR_CLOCK_GENERATOR_SYSTEM_NAME: &[u8] = b"sys";
const VENDOR_RESET_GENERATOR_SYSTEM_NAME: &[u8] = b"syscrg";

/// One way a device tree names a domain's window: a node's `compatible`, and the `reg-names`
/// entry that selects the window when the node carries several.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct WindowSpelling {
    /// The node's `compatible` string.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    pub compatible: &'static [u8],
    /// The `reg-names` entry naming the window, or `None` for a node whose single `reg` is it.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    pub window: Option<&'static [u8]>,
}

/// How many `reg` entries a matched node may carry. Five, because the vendor `rstgen` node names
/// five windows and a short buffer would silently truncate the list `reg-names` is indexing into.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
pub const MAXIMUM_REGISTER_ENTRIES: usize = 5;

/// **Where the domain `D`'s registers are, in every spelling the two trees use.**
///
/// A caller tries [`RegisterWindow::spellings`] in order, the upstream tree's first, and asks
/// [`RegisterWindow::locate`] about the first node that matches; a tree that names none of them gets
/// [`RegisterWindow::fallback`], the constant both published trees agree on, with
/// [`WindowLocation::is_from_tree`] false. The two vendor nodes carry several windows and are indexed
/// by `reg-names`, not position. An answer is not evidence that the machine is a JH7110.
///
/// OpenBSD's `stfclock_attach` maps its node's one `reg` and picks the domain's functions by
/// comparing the node's `compatible` when the driver runs (\[openbsd-stfclock\]). Here the domain
/// is part of the window's type, and its locations keep it.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
pub struct RegisterWindow<D> {
    pub(crate) spellings: &'static [WindowSpelling],
    pub(crate) base_physical_address: u64,
    pub(crate) size_bytes: u64,
    domain: PhantomData<fn() -> D>,
}

impl<D> Clone for RegisterWindow<D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D> Copy for RegisterWindow<D> {}

impl<D> PartialEq for RegisterWindow<D> {
    fn eq(&self, other: &Self) -> bool {
        (self.spellings, self.base_physical_address, self.size_bytes)
            == (
                other.spellings,
                other.base_physical_address,
                other.size_bytes,
            )
    }
}

impl<D> Eq for RegisterWindow<D> {}

impl<D> core::fmt::Debug for RegisterWindow<D> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("RegisterWindow")
            .field("spellings", &self.spellings)
            .field("base_physical_address", &self.base_physical_address)
            .field("size_bytes", &self.size_bytes)
            .finish()
    }
}

impl<D> RegisterWindow<D> {
    /// The spellings to try, in order.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn spellings(&self) -> &'static [WindowSpelling] {
        self.spellings
    }

    /// The window's base in both published trees.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn base_physical_address(&self) -> u64 {
        self.base_physical_address
    }

    /// The window's size in both published trees.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn size_bytes(&self) -> u64 {
        self.size_bytes
    }

    /// The answer for a tree that names none of [`RegisterWindow::spellings`].
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn fallback(&self) -> WindowLocation<D> {
        WindowLocation {
            base_physical_address: self.base_physical_address,
            size_bytes: self.size_bytes,
            from_tree: false,
            compatible: None,
            domain: PhantomData,
        }
    }

    /// **Where this window is**, by one of its own `spelling`s, from the matched node's `reg`
    /// entries and, for a spelling with a [`WindowSpelling::window`], its `reg-names`.
    ///
    /// # Errors
    ///
    /// Picking a window by position because one tree happened to put it there is a fact nobody
    /// wrote down, so each of these is refused, and [`RegisterWindow::fallback`] is the honest
    /// answer instead:
    ///
    /// - [`Error::SpellingOfAnotherWindow`] when `spelling` is not one of
    ///   [`RegisterWindow::spellings`], so another domain's spelling cannot make a location of `D`.
    /// - [`Error::RegisterEntriesAbsent`] when the node has no `reg` entry.
    /// - [`Error::RegisterNamesAbsent`] when a multi-window spelling's node has no `reg-names`.
    /// - [`Error::RegisterNameNotFound`] when its `reg-names` lacks the entry.
    /// - [`Error::RegisterNamePastEntries`] when its `reg-names` names one past the end of `reg`.
    ///
    /// The entries and names are the caller's word: nothing here can tell that they came from the
    /// node the spelling matched.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Error, PhysicalRegion, ALWAYS_ON_WINDOW, SYSTEM_TOP_GROUP_WINDOW};
    ///
    /// let region = PhysicalRegion { base_physical_address: 0x1023_0000, size_bytes: 0x1_0000 };
    /// let spelling = &SYSTEM_TOP_GROUP_WINDOW.spellings()[0];
    /// let location = SYSTEM_TOP_GROUP_WINDOW.locate(spelling, &[region], None)?;
    /// assert!(location.is_from_tree());
    /// assert_eq!(
    ///     ALWAYS_ON_WINDOW.locate(spelling, &[region], None),
    ///     Err(Error::SpellingOfAnotherWindow)
    /// );
    /// # Ok::<(), Error>(())
    /// ```
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    pub fn locate(
        &self,
        spelling: &WindowSpelling,
        regions: &[PhysicalRegion],
        register_names: Option<&[u8]>,
    ) -> Result<WindowLocation<D>, Error> {
        if !self.spellings.contains(spelling) {
            return Err(Error::SpellingOfAnotherWindow);
        }
        if regions.is_empty() {
            return Err(Error::RegisterEntriesAbsent);
        }
        let index = match spelling.window {
            None => 0,
            Some(want) => {
                let names = register_names.ok_or(Error::RegisterNamesAbsent)?;
                let index = name_index(names, want).ok_or(Error::RegisterNameNotFound)?;
                if index >= regions.len() {
                    return Err(Error::RegisterNamePastEntries {
                        index,
                        entry_count: regions.len(),
                    });
                }
                index
            }
        };
        let region = regions[index];
        Ok(WindowLocation {
            base_physical_address: region.base_physical_address,
            size_bytes: region.size_bytes,
            from_tree: true,
            compatible: Some(spelling.compatible),
            domain: PhantomData,
        })
    }
}

/// **The STG window**, where the TRNG's clocks and reset live.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "stg", alias = "STG_WINDOW")]
pub const SYSTEM_TOP_GROUP_WINDOW: RegisterWindow<SystemTopGroup> = RegisterWindow {
    spellings: &[
        WindowSpelling {
            compatible: COMPATIBLE_SYSTEM_TOP_GROUP_CLOCK_AND_RESET_GENERATOR,
            window: None,
        },
        WindowSpelling {
            compatible: COMPATIBLE_VENDOR_CLOCK_GENERATOR,
            window: Some(VENDOR_CLOCK_GENERATOR_SYSTEM_TOP_GROUP_NAME),
        },
        WindowSpelling {
            compatible: COMPATIBLE_VENDOR_RESET_GENERATOR,
            window: Some(VENDOR_RESET_GENERATOR_SYSTEM_TOP_GROUP_NAME),
        },
    ],
    base_physical_address: SYSTEM_TOP_GROUP_BASE_PHYSICAL_ADDRESS,
    size_bytes: SYSTEM_TOP_GROUP_SIZE_BYTES,
    domain: PhantomData,
};

/// **The always-on window**, where `gmac0`'s bus clocks, transmit clock and resets live.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "aon", alias = "AON_WINDOW")]
pub const ALWAYS_ON_WINDOW: RegisterWindow<AlwaysOn> = RegisterWindow {
    spellings: &[
        WindowSpelling {
            compatible: COMPATIBLE_ALWAYS_ON_CLOCK_AND_RESET_GENERATOR,
            window: None,
        },
        WindowSpelling {
            compatible: COMPATIBLE_VENDOR_CLOCK_GENERATOR,
            window: Some(VENDOR_CLOCK_GENERATOR_ALWAYS_ON_NAME),
        },
        WindowSpelling {
            compatible: COMPATIBLE_VENDOR_RESET_GENERATOR,
            window: Some(VENDOR_RESET_GENERATOR_ALWAYS_ON_NAME),
        },
    ],
    base_physical_address: ALWAYS_ON_BASE_PHYSICAL_ADDRESS,
    size_bytes: ALWAYS_ON_SIZE_BYTES,
    domain: PhantomData,
};

/// **The SYS window**, where I2C5's clock and reset live.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "sys", alias = "SYS_WINDOW")]
pub const SYSTEM_WINDOW: RegisterWindow<System> = RegisterWindow {
    spellings: &[
        WindowSpelling {
            compatible: COMPATIBLE_SYSTEM_CLOCK_AND_RESET_GENERATOR,
            window: None,
        },
        WindowSpelling {
            compatible: COMPATIBLE_VENDOR_CLOCK_GENERATOR,
            window: Some(VENDOR_CLOCK_GENERATOR_SYSTEM_NAME),
        },
        WindowSpelling {
            compatible: COMPATIBLE_VENDOR_RESET_GENERATOR,
            window: Some(VENDOR_RESET_GENERATOR_SYSTEM_NAME),
        },
    ],
    base_physical_address: SYSTEM_BASE_PHYSICAL_ADDRESS,
    size_bytes: SYSTEM_SIZE_BYTES,
    domain: PhantomData,
};

/// **The ISP window**, where the camera pipeline's own clocks and resets live. It answers only
/// after the PMU's `JH7110_PD_ISP` domain and [`SYSTEM`]'s parent clocks are on; see
/// [`IMAGE_SIGNAL_PROCESSOR`].
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "isp", alias = "ISP_WINDOW")]
pub const IMAGE_SIGNAL_PROCESSOR_WINDOW: RegisterWindow<ImageSignalProcessor> = RegisterWindow {
    spellings: &[
        WindowSpelling {
            compatible: COMPATIBLE_IMAGE_SIGNAL_PROCESSOR_CLOCK_AND_RESET_GENERATOR,
            window: None,
        },
        WindowSpelling {
            compatible: COMPATIBLE_VENDOR_IMAGE_SIGNAL_PROCESSOR_CLOCK_GENERATOR,
            window: Some(VENDOR_CLOCK_GENERATOR_IMAGE_SIGNAL_PROCESSOR_NAME),
        },
        WindowSpelling {
            compatible: COMPATIBLE_VENDOR_RESET_GENERATOR,
            window: Some(VENDOR_RESET_GENERATOR_IMAGE_SIGNAL_PROCESSOR_NAME),
        },
    ],
    base_physical_address: IMAGE_SIGNAL_PROCESSOR_BASE_PHYSICAL_ADDRESS,
    size_bytes: IMAGE_SIGNAL_PROCESSOR_SIZE_BYTES,
    domain: PhantomData,
};

/// **The VOUT window**, where the display, HDMI and MIPI DSI clocks and resets live. It answers
/// only after the PMU's `JH7110_PD_VOUT` domain and [`SYSTEM`]'s parent clocks are on; see
/// [`VIDEO_OUTPUT`].
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "vout", alias = "VOUT_WINDOW")]
pub const VIDEO_OUTPUT_WINDOW: RegisterWindow<VideoOutput> = RegisterWindow {
    spellings: &[
        WindowSpelling {
            compatible: COMPATIBLE_VIDEO_OUTPUT_CLOCK_AND_RESET_GENERATOR,
            window: None,
        },
        WindowSpelling {
            compatible: COMPATIBLE_VENDOR_VIDEO_OUTPUT_CLOCK_GENERATOR,
            window: Some(VENDOR_CLOCK_GENERATOR_VIDEO_OUTPUT_NAME),
        },
        WindowSpelling {
            compatible: COMPATIBLE_VENDOR_RESET_GENERATOR,
            window: Some(VENDOR_RESET_GENERATOR_VIDEO_OUTPUT_NAME),
        },
    ],
    base_physical_address: VIDEO_OUTPUT_BASE_PHYSICAL_ADDRESS,
    size_bytes: VIDEO_OUTPUT_SIZE_BYTES,
    domain: PhantomData,
};

/// **One entry of a node's `reg`**: where a register window starts and how long it is.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PhysicalRegion {
    /// Physical base of the window.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    pub base_physical_address: u64,
    /// Its size in bytes.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    pub size_bytes: u64,
}
