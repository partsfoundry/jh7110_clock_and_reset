//! Reading a device node's `clocks` and `resets` into typed steps, one specifier at a time.

use crate::*;

/// **A device node's `clocks` and `resets`**, the two properties [`DeviceSpecifiers`] reads. A
/// property is absent until its method names it: [`new`](DeviceProperties::new) states neither.
///
/// Each property is named at the call, `DeviceProperties::new().with_clocks(c).with_resets(r)`, so
/// two adjacent byte slices cannot be swapped without the swap showing. The fields are private and
/// the type is `#[non_exhaustive]`, so a later release can add a property as one more method
/// without breaking a caller.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::DeviceProperties;
///
/// let clocks = [0, 0, 0, 1, 0, 0, 0, 2];
/// let properties = DeviceProperties::new().with_clocks(&clocks);
/// assert_eq!(properties.clocks(), Some(&clocks[..]));
/// assert_eq!(properties.resets(), None);
/// assert_eq!(DeviceProperties::default(), DeviceProperties::new());
/// ```
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct DeviceProperties<'a> {
    clocks: Option<&'a [u8]>,
    resets: Option<&'a [u8]>,
}

impl<'a> DeviceProperties<'a> {
    /// A node that states neither property.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            clocks: None,
            resets: None,
        }
    }

    /// The node's `clocks`: specifiers of a phandle and as many cells as its provider's
    /// `#clock-cells` says.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn with_clocks(self, clocks: &'a [u8]) -> Self {
        Self {
            clocks: Some(clocks),
            ..self
        }
    }

    /// The node's `resets`: specifiers of a phandle and as many cells as its provider's
    /// `#reset-cells` says.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn with_resets(self, resets: &'a [u8]) -> Self {
        Self {
            resets: Some(resets),
            ..self
        }
    }

    /// The node's `clocks`, or `None` when the node does not state the property.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn clocks(&self) -> Option<&'a [u8]> {
        self.clocks
    }

    /// The node's `resets`, or `None` when the node does not state the property.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn resets(&self) -> Option<&'a [u8]> {
        self.resets
    }
}

/// **What one specifier of a node's `clocks` or `resets` names**, as [`DeviceSpecifiers`] yields
/// it: a step of one of the three domains that walk reads, typed by its domain, or a specifier
/// this crate makes no step of. The ISP and VOUT domains have their own constants, windows and
/// plans, but this walk does not read their providers.
///
/// It is `#[non_exhaustive]`: a later release can add a domain. A `match`'s catch-all arm must
/// refuse, as it does for an [`Other`](DeviceSpecifier::Other) the caller does not know: the node
/// needs a step the caller cannot take.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DeviceSpecifier<'a> {
    /// A clock to enable or a reset to release in the SYS domain.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    System(Step<System>),
    /// A clock to enable or a reset to release in the STG domain.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    SystemTopGroup(Step<SystemTopGroup>),
    /// A clock to enable or a reset to release in the always-on domain.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    AlwaysOn(Step<AlwaysOn>),
    /// **A specifier this crate makes no step of**: another provider's, or a JH7110 provider's
    /// number that has no register word in the three domains this walk reads. The vendor tree's
    /// virtual clock 298 is one; any specifier of an ISP or VOUT provider is another, since this
    /// walk does not read those two domains. The caller sees it and decides what it costs.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    Other {
        /// The provider's pointer handle, the device tree `phandle`.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        #[doc(alias = "phandle")]
        pointer_handle: u32,
        /// The specifier's cells after the phandle, as many as the provider's `#clock-cells` or
        /// `#reset-cells` says, read in place from the property.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        cells: &'a [u8],
    },
}

/// Which of the three domains this walk reads a provider's number falls in.
#[derive(Clone, Copy)]
enum DescribedDomain {
    System,
    SystemTopGroup,
    AlwaysOn,
}

/// **Where each domain's numbers start in the vendor U-Boot's one numbering**, for clocks then
/// resets. The vendor numbers its clocks SYS from 0, STG from 190 and always-on from 219, the
/// first after `JH7110_CLK_SYS_REG_END` and `JH7110_CLK_STG_REG_END` (\[vendor-ids\]). It
/// numbers its resets SYS from 0, STG from 128 (`RSTN_U0_STG_SYSCON_PRESETN`) and always-on from
/// 160 (`RSTN_U0_DW_GMAC5_AXI64_AXI`) (\[vendor-reset-ids\]). Each group is as long as the
/// upstream bindings' count for its domain.
///
/// [vendor-reset-ids]: https://github.com/starfive-tech/u-boot/blob/1ae835c25e3d8b7bc3c8981fb720f030c1892d57/include/dt-bindings/reset/starfive-jh7110.h
const VENDOR_GROUP_STARTS: [[(u32, DescribedDomain); 3]; 2] = [
    [
        (0, DescribedDomain::System),
        (190, DescribedDomain::SystemTopGroup),
        (219, DescribedDomain::AlwaysOn),
    ],
    [
        (0, DescribedDomain::System),
        (128, DescribedDomain::SystemTopGroup),
        (160, DescribedDomain::AlwaysOn),
    ],
];

/// `index`'s step in `domain`, or `None` past the domain's counts.
const fn step_in<D>(domain: &Domain<D>, index: u32, is_clock: bool) -> Option<Step<D>> {
    if is_clock {
        let clock = ClockId::new(index);
        match domain.clock_offset(clock) {
            Some(_) => Some(Step::EnableClock(clock)),
            None => None,
        }
    } else {
        let reset = ResetId::new(index);
        match domain.reset_bit(reset) {
            Some(_) => Some(Step::DeassertReset(reset)),
            None => None,
        }
    }
}

impl DescribedDomain {
    /// How many clocks or resets this domain has.
    const fn count(self, is_clock: bool) -> u32 {
        let (clocks, resets) = match self {
            DescribedDomain::System => (SYSTEM.clock_count(), SYSTEM.reset_count()),
            DescribedDomain::SystemTopGroup => (
                SYSTEM_TOP_GROUP.clock_count(),
                SYSTEM_TOP_GROUP.reset_count(),
            ),
            DescribedDomain::AlwaysOn => (ALWAYS_ON.clock_count(), ALWAYS_ON.reset_count()),
        };
        if is_clock { clocks } else { resets }
    }

    /// `index` of this domain as a typed specifier, or `None` past its counts.
    fn specifier<'a>(self, index: u32, is_clock: bool) -> Option<DeviceSpecifier<'a>> {
        match self {
            DescribedDomain::System => {
                step_in(&SYSTEM, index, is_clock).map(DeviceSpecifier::System)
            }
            DescribedDomain::SystemTopGroup => {
                step_in(&SYSTEM_TOP_GROUP, index, is_clock).map(DeviceSpecifier::SystemTopGroup)
            }
            DescribedDomain::AlwaysOn => {
                step_in(&ALWAYS_ON, index, is_clock).map(DeviceSpecifier::AlwaysOn)
            }
        }
    }
}

/// **Which numbering a provider's `compatible` gives its specifiers**: one domain of the upstream
/// tree, the vendor tree's one numbering, or neither.
fn numbering(compatible: &[u8], is_clock: bool) -> Option<Option<DescribedDomain>> {
    let vendor = if is_clock {
        COMPATIBLE_VENDOR_CLOCK_GENERATOR
    } else {
        COMPATIBLE_VENDOR_RESET_GENERATOR
    };
    compatible.split(|&b| b == 0).find_map(|c| match c {
        c if c == COMPATIBLE_SYSTEM_CLOCK_AND_RESET_GENERATOR => {
            Some(Some(DescribedDomain::System))
        }
        c if c == COMPATIBLE_SYSTEM_TOP_GROUP_CLOCK_AND_RESET_GENERATOR => {
            Some(Some(DescribedDomain::SystemTopGroup))
        }
        c if c == COMPATIBLE_ALWAYS_ON_CLOCK_AND_RESET_GENERATOR => {
            Some(Some(DescribedDomain::AlwaysOn))
        }
        c if c == vendor => Some(None),
        _ => None,
    })
}

/// **The specifiers of a node's `clocks`, then its `resets`, one at a time**, read in place from
/// the two properties, so nothing is copied and no node is too long for it.
///
/// Each item is a `Result`. A specifier of a provider this crate knows, with a number inside its
/// domain, is a typed step ([`DeviceSpecifier::System`], [`DeviceSpecifier::SystemTopGroup`] or
/// [`DeviceSpecifier::AlwaysOn`]). A specifier of another provider, or of a number with no
/// register word, is [`DeviceSpecifier::Other`], with its phandle and its cells, so nothing is
/// passed over unseen. A malformed specifier is an [`Error`], and the iterator ends after it,
/// since the rest of the property can no longer be read in step.
///
/// **A step is what the node names, not a known gate.** Every number inside a domain's counts is
/// an enable or a release, whether or not its word has a gate. The upstream `gmac0` node names the
/// gateless inverter `JH7110_AONCLK_GMAC0_TX_INV` (6), and neither the transmit gate (5) nor the
/// parent of `gtxc` (108); OpenBSD's `stfclock` turns 6 into 5 and passes over every number that
/// is not a gate it knows (\[openbsd-stfclock\]). For `gmac0`, walk [`Gmac0BringUp`] instead.
///
/// The known providers are the upstream tree's three controllers this walk reads (`syscrg`,
/// `stgcrg`, `aoncrg`) and the vendor U-Boot's `clkgen` and `rstgen` nodes, whose one numbering is
/// split by domain here. The ISP and VOUT controllers are not among them.
/// `provider(phandle, name)` returns the property `name` of the node carrying `phandle`, as the
/// caller's device-tree reader finds it. An answer is not evidence of a JH7110.
///
/// **Validate first, then walk and act.** [`DeviceSpecifiers::validate`] walks a clone to the end,
/// so a caller learns of a malformed fifth specifier before it has enabled the first four clocks.
/// The pattern assumes `provider` answers the same on both walks.
///
/// OpenBSD acts during the walk: `clock_enable_all` and `reset_deassert_all` pass index -1 to
/// `clock_enable_idx` and `reset_deassert_idx`, which call the provider's driver for each entry as
/// they read it, and `clock_next_clock` reads an absent `#clock-cells` as zero cells
/// (\[openbsd-ofw-clock\]). Here
/// the crate refuses an absent count, only reads, and leaves the registers to the caller's driver.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Clone)]
pub struct DeviceSpecifiers<'a, P> {
    clocks: &'a [u8],
    clocks_length_bytes: usize,
    resets: &'a [u8],
    resets_length_bytes: usize,
    provider: P,
    failed: bool,
}

impl<P> core::fmt::Debug for DeviceSpecifiers<'_, P> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("DeviceSpecifiers")
            .field("clocks", &self.clocks)
            .field("resets", &self.resets)
            .field("failed", &self.failed)
            .finish_non_exhaustive()
    }
}

impl<'a, P> DeviceSpecifiers<'a, P> {
    /// **The specifiers of a node's `clocks` and `resets`.** Either property may be `None`, and a
    /// node naming neither yields nothing. Nothing is read until the first item is asked for.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{
    ///     DeviceProperties, DeviceSpecifier, DeviceSpecifiers, Step,
    /// };
    ///
    /// let provider = |_phandle: u32, name: &[u8]| -> Result<Option<&[u8]>, ()> {
    ///     Ok(match name {
    ///         b"compatible" => Some(b"starfive,jh7110-syscrg\0"),
    ///         _ => Some(&[0, 0, 0, 1]),
    ///     })
    /// };
    /// // A node that names neither property yields nothing.
    /// let mut none = DeviceSpecifiers::new(DeviceProperties::default(), provider);
    /// assert!(none.next().is_none());
    ///
    /// // A node with one clock, number 143 of `syscrg` at phandle 1, yields it first.
    /// let clocks = [0, 0, 0, 1, 0, 0, 0, 143];
    /// let properties = DeviceProperties::new().with_clocks(&clocks);
    /// let mut specifiers = DeviceSpecifiers::new(properties, provider);
    /// match specifiers.next() {
    ///     Some(Ok(DeviceSpecifier::System(Step::EnableClock(clock)))) => {
    ///         assert_eq!(clock.index(), 143);
    ///     }
    ///     other => panic!("expected the clock, got {other:?}"),
    /// }
    /// ```
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub fn new(properties: DeviceProperties<'a>, provider: P) -> Self {
        let clocks = properties.clocks().unwrap_or(&[]);
        let resets = properties.resets().unwrap_or(&[]);
        DeviceSpecifiers {
            clocks,
            clocks_length_bytes: clocks.len(),
            resets,
            resets_length_bytes: resets.len(),
            provider,
            failed: false,
        }
    }
}

impl<'a, 't, E, P> DeviceSpecifiers<'a, P>
where
    P: FnMut(u32, &[u8]) -> Result<Option<&'t [u8]>, E> + Clone,
{
    /// **Walk a clone to the end and answer its first error**, leaving this iterator where it
    /// was, so a caller can refuse a node before it acts on any of it.
    ///
    /// # Errors
    ///
    /// The first error the walk yields; see [`DeviceSpecifiers`]'s `Iterator` implementation.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{
    ///     ClockId, DeviceProperties, DeviceSpecifier, DeviceSpecifiers, Error, ResetId, Step,
    /// };
    ///
    /// // The I2C5 node of the upstream tree: one clock and one reset of `syscrg`, phandle 1.
    /// let clocks = [0, 0, 0, 1, 0, 0, 0, 143];
    /// let resets = [0, 0, 0, 1, 0, 0, 0, 81];
    /// let properties = DeviceProperties::new().with_clocks(&clocks).with_resets(&resets);
    /// let provider = |_phandle: u32, name: &[u8]| -> Result<Option<&[u8]>, ()> {
    ///     Ok(match name {
    ///         b"compatible" => Some(b"starfive,jh7110-syscrg\0"),
    ///         _ => Some(&[0, 0, 0, 1]),
    ///     })
    /// };
    /// let specifiers = DeviceSpecifiers::new(properties, provider);
    ///
    /// // Validate first, then walk and act.
    /// specifiers.validate()?;
    /// let mut steps = specifiers.map(Result::unwrap);
    /// assert_eq!(steps.next(), Some(DeviceSpecifier::System(Step::EnableClock(ClockId::new(143)))));
    /// assert_eq!(steps.next(), Some(DeviceSpecifier::System(Step::DeassertReset(ResetId::new(81)))));
    /// assert_eq!(steps.next(), None);
    /// # Ok::<(), Error<()>>(())
    /// ```
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    pub fn validate(&self) -> Result<(), Error<E>> {
        self.clone().try_for_each(|item| item.map(drop))
    }
}

impl<'a, 't, E, P> DeviceSpecifiers<'a, P>
where
    P: FnMut(u32, &[u8]) -> Result<Option<&'t [u8]>, E>,
{
    /// Read the next specifier of `clocks` (`is_clock`) or `resets`.
    fn read(&mut self, is_clock: bool) -> Result<DeviceSpecifier<'a>, Error<E>> {
        let (property, list, length_bytes, cells_name) = if is_clock {
            (
                "clocks",
                self.clocks,
                self.clocks_length_bytes,
                &b"#clock-cells"[..],
            )
        } else {
            (
                "resets",
                self.resets,
                self.resets_length_bytes,
                &b"#reset-cells"[..],
            )
        };
        let partial = Error::PartialSpecifier {
            property,
            length_bytes,
        };
        let Some((pointer_handle, rest)) = list.split_first_chunk::<4>() else {
            return Err(partial);
        };
        let pointer_handle = u32::from_be_bytes(*pointer_handle);
        let provider = &mut self.provider;
        let mut lookup =
            |name: &[u8]| provider(pointer_handle, name).map_err(|source| Error::Lookup { source });
        let cell_count = match lookup(cells_name)? {
            Some(&[a, b, c, d]) => u32::from_be_bytes([a, b, c, d]),
            _ => {
                return Err(Error::ProviderCellsUnreadable {
                    property,
                    pointer_handle,
                });
            }
        };
        let numbering = lookup(b"compatible")?.and_then(|c| numbering(c, is_clock));
        if numbering.is_some() && cell_count != 1 {
            return Err(Error::ProviderNotOneCell {
                property,
                pointer_handle,
            });
        }
        let Some(cells_length) = usize::try_from(cell_count)
            .ok()
            .and_then(|count| count.checked_mul(4))
            .filter(|&length| length <= rest.len())
        else {
            return Err(partial);
        };
        let (cells, after) = rest.split_at(cells_length);
        if is_clock {
            self.clocks = after;
        } else {
            self.resets = after;
        }
        let other = DeviceSpecifier::Other {
            pointer_handle,
            cells,
        };
        let (Some(numbering), &[a, b, c, d]) = (numbering, cells) else {
            return Ok(other);
        };
        let id = u32::from_be_bytes([a, b, c, d]);
        let typed = match numbering {
            Some(domain) => domain.specifier(id, is_clock),
            None => VENDOR_GROUP_STARTS[usize::from(!is_clock)]
                .iter()
                .find(|&&(start, domain)| {
                    id.checked_sub(start)
                        .is_some_and(|index| index < domain.count(is_clock))
                })
                .and_then(|&(start, domain)| domain.specifier(id - start, is_clock)),
        };
        Ok(typed.unwrap_or(other))
    }
}

impl<'a, 't, E, P> Iterator for DeviceSpecifiers<'a, P>
where
    P: FnMut(u32, &[u8]) -> Result<Option<&'t [u8]>, E>,
{
    type Item = Result<DeviceSpecifier<'a>, Error<E>>;

    /// At least one item while either property has bytes left, and at most one per four bytes
    /// left, since a specifier is a phandle at least and an error ends the walk; none once it has
    /// ended.
    fn size_hint(&self) -> (usize, Option<usize>) {
        if self.failed {
            return (0, Some(0));
        }
        let left = self.clocks.len() + self.resets.len();
        (usize::from(left != 0), Some(left.div_ceil(4)))
    }

    /// The next specifier, from `clocks` and then from `resets`.
    ///
    /// # Errors
    ///
    /// Each item is one of these at most once, and the iterator ends after it:
    ///
    /// - [`Error::PartialSpecifier`] when the rest of a property is shorter than a phandle and
    ///   the cells its provider declares.
    /// - [`Error::ProviderCellsUnreadable`] when a provider has no one-word `#clock-cells` or
    ///   `#reset-cells`, so the specifier's length is unknown.
    /// - [`Error::ProviderNotOneCell`] when a JH7110 provider declares other than one cell.
    /// - [`Error::Lookup`] with the first error `provider` returns.
    fn next(&mut self) -> Option<Self::Item> {
        if self.failed {
            return None;
        }
        let is_clock = if !self.clocks.is_empty() {
            true
        } else if !self.resets.is_empty() {
            false
        } else {
            return None;
        };
        let item = self.read(is_clock);
        self.failed = item.is_err();
        Some(item)
    }
}

impl<'t, E, P> core::iter::FusedIterator for DeviceSpecifiers<'_, P> where
    P: FnMut(u32, &[u8]) -> Result<Option<&'t [u8]>, E>
{
}
