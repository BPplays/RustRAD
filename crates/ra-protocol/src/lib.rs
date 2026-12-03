use std::net::Ipv6Addr;
use std::time::Duration;
use std::num::NonZeroU32;
use ipnet::Ipv6Net;
use std::num::{NonZeroU16};


#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct FiniteSecondsNonZeroU32(u32);

impl FiniteSecondsNonZeroU32 {
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(u32::MAX - 1);

    /// Creates a finite seconds lifetime.
    ///
    /// Returns `None` if the value is reserved for infinity.
    pub const fn new(seconds: u32) -> Option<Self> {
        if seconds == u32::MAX {
            None
        } else {
            Some(Self(seconds))
        }
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FiniteSeconds32Error;

impl TryFrom<u32> for FiniteSecondsNonZeroU32 {
    type Error = FiniteSeconds32Error;

    fn try_from(seconds: u32) -> Result<Self, Self::Error> {
        Self::new(seconds).ok_or(FiniteSeconds32Error)
    }
}

/// A 32-bit seconds lifetime with an infinity representation.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum InfiniteLifetime {
    Finite(FiniteSecondsNonZeroU32),
    Infinite,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum WithdrawInfiniteLifetime {
    Withdraw,
    Finite(FiniteSecondsNonZeroU32),
    Infinite,
}

/// Router lifetime: zero disables default-router status.
/// All nonzero u16 values are finite.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum RouterLifetime {
    NotDefaultRouter,
    Finite(NonZeroU16),
}

/// A nonzero time in milliseconds, encoded as u32.
/// Zero is represented by Option::None.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Milliseconds32(NonZeroU32);

/// PREF64 lifetime in units of 8 seconds.
/// The encoded value must be between 0 and 8191.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct ScaledLifetime(u16);



#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum RouterPreference {
    Low,
    Medium,
    High,
}
impl RouterPreference {
    pub(crate) const fn flag_bits(self) -> u8 {
        match self {
            // Prf values in bits 4:3: 11 = low, 00 = medium, 01 = high.
            Self::Low => 0b11 << 3,
            Self::Medium => 0b00 << 3,
            Self::High => 0b01 << 3,
        }
    }

    pub(crate) fn from_flag_bits(value: u8) -> Option<Self> {
        match (value >> 3) & 0b11 {
            0b11 => Some(Self::Low),
            0b00 => Some(Self::Medium),
            0b01 => Some(Self::High),
            // 10 is reserved by RFC 4191.
            _ => None,
        }
    }
}


#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouterAdvertisement {
    pub current_hop_limit: u8,
    pub managed: bool,
    pub other_config: bool,
    pub preference: RouterPreference,

    pub router_lifetime: RouterLifetime,
    pub reachable_time: Option<Milliseconds32>,
    pub retransmit_timer: Option<Milliseconds32>,

    pub options: Vec<RaOption>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RaOption {
    SourceLinkLayerAddress(Vec<u8>),

    Mtu(u32),

    PrefixInformation {
        prefix: Ipv6Net,
        on_link: bool,
        autonomous: bool,
        valid_lifetime: WithdrawInfiniteLifetime,
        preferred_lifetime: WithdrawInfiniteLifetime,
    },

    RouteInformation {
        prefix: Ipv6Addr,
        prefix_length: u8,
        preference: RouterPreference,
        lifetime: WithdrawInfiniteLifetime,
    },

    Rdnss {
        servers: Vec<Ipv6Addr>,
        lifetime: WithdrawInfiniteLifetime,
    },

    Dnssl {
        domains: Vec<String>,
        lifetime: InfiniteLifetime,
    },

    Pref64 {
        prefix: Ipv6Net,
        lifetime: ScaledLifetime,
    },

    Unknown {
        option_type: u8,
        data: Vec<u8>,
    },
}

pub fn duration_to_scaled_lifetime(d: Duration, scale: u32) -> u32 {
    assert!(scale != 0, "lifetime scale must be nonzero");

    let scale_nanos = u128::from(scale) * 1_000_000_000;
    let nanos = d.as_nanos();

    let units =
        nanos / scale_nanos
        + if nanos % scale_nanos != 0 { 1 } else { 0 };

    units.min(u128::from(u32::MAX)) as u32
}
#[cfg(test)]
mod tests {
    use super::duration_to_scaled_lifetime;
    use std::time::Duration;

    #[test]
    fn rounds_up_at_scale_boundaries() {
        assert_eq!(duration_to_scaled_lifetime(Duration::ZERO, 8), 0);
        assert_eq!(duration_to_scaled_lifetime(Duration::from_nanos(1), 8), 1);
        assert_eq!(duration_to_scaled_lifetime(Duration::from_secs(8), 8), 1);
        assert_eq!(duration_to_scaled_lifetime(Duration::from_millis(8001), 8), 2);
        assert_eq!(duration_to_scaled_lifetime(Duration::from_secs(16), 8), 2);
    }
}

