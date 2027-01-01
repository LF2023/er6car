//! One authoritative guard per supervisor. Leases are logical reservations.
//! The supervisor must verify real device cleanup before reporting success.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectionOwner {
    Factory,
    HiCar,
    CarPlay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Leases {
    pub audio: bool,
    pub display: bool,
    pub bluetooth: bool,
    pub input: bool,
}

impl Leases {
    const ALL: Self = Self {
        audio: true,
        display: true,
        bluetooth: true,
        input: true,
    };
}

/// Supervisor observations for the current session only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RestoreStatus {
    pub released: Leases,
    pub factory_bt_restored: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardError {
    InvalidRequester,
    Busy(ProjectionOwner),
    NotOwner,
    RestoreIncomplete,
}

#[derive(Debug)]
pub struct CoexistenceGuard {
    owner: ProjectionOwner,
}

impl Default for CoexistenceGuard {
    fn default() -> Self {
        Self { owner: ProjectionOwner::Factory }
    }
}

impl CoexistenceGuard {
    /// Construct only after checking the factory baseline.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn owner(&self) -> ProjectionOwner {
        self.owner
    }

    /// Reserve all four resources together, even during partial cleanup.
    pub fn leases(&self) -> Leases {
        match self.owner {
            ProjectionOwner::Factory => Leases::default(),
            ProjectionOwner::HiCar | ProjectionOwner::CarPlay => Leases::ALL,
        }
    }

    pub fn acquire(&mut self, requester: ProjectionOwner) -> Result<(), GuardError> {
        if requester == ProjectionOwner::Factory {
            return Err(GuardError::InvalidRequester);
        }
        if self.owner != ProjectionOwner::Factory {
            return Err(GuardError::Busy(self.owner));
        }
        self.owner = requester;
        Ok(())
    }

    pub fn release(
        &mut self,
        requester: ProjectionOwner,
        status: RestoreStatus,
    ) -> Result<(), GuardError> {
        if requester == ProjectionOwner::Factory || requester != self.owner {
            return Err(GuardError::NotOwner);
        }
        if status.released != Leases::ALL || !status.factory_bt_restored {
            return Err(GuardError::RestoreIncomplete);
        }
        self.owner = ProjectionOwner::Factory;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{ProjectionOwner::*, *};

    const CLEAN: RestoreStatus = RestoreStatus {
        released: Leases::ALL,
        factory_bt_restored: true,
    };

    #[test]
    fn factory_is_idle_and_cannot_request() {
        let mut guard = CoexistenceGuard::new();
        assert_eq!(guard.acquire(Factory), Err(GuardError::InvalidRequester));
        assert_eq!(guard.release(Factory, CLEAN), Err(GuardError::NotOwner));
        assert_eq!(guard.owner(), Factory);
        assert_eq!(guard.leases(), Leases::default());
    }

    #[test]
    fn handoff_requires_factory_in_both_directions() {
        for (first, second) in [(HiCar, CarPlay), (CarPlay, HiCar)] {
            let mut guard = CoexistenceGuard::new();
            guard.acquire(first).unwrap();
            assert_eq!(guard.acquire(second), Err(GuardError::Busy(first)));
            assert_eq!(guard.acquire(first), Err(GuardError::Busy(first)));
            assert_eq!(guard.release(second, CLEAN), Err(GuardError::NotOwner));
            assert_eq!(guard.owner(), first);
            assert_eq!(guard.leases(), Leases::ALL);
            guard.release(first, CLEAN).unwrap();
            assert_eq!(guard.owner(), Factory);
            assert_eq!(guard.leases(), Leases::default());
            assert_eq!(guard.release(first, CLEAN), Err(GuardError::NotOwner));
            guard.acquire(second).unwrap();
            assert_eq!(guard.owner(), second);
            guard.release(second, CLEAN).unwrap();
            assert_eq!(guard.owner(), Factory);
        }
    }

    #[test]
    fn any_missing_confirmation_blocks_handoff_until_retry() {
        for missing in 0..5 {
            let mut guard = CoexistenceGuard::new();
            guard.acquire(HiCar).unwrap();
            let mut status = CLEAN;
            match missing {
                0 => status.released.audio = false,
                1 => status.released.display = false,
                2 => status.released.bluetooth = false,
                3 => status.released.input = false,
                _ => status.factory_bt_restored = false,
            }
            assert_eq!(guard.release(HiCar, status), Err(GuardError::RestoreIncomplete));
            assert_eq!(guard.owner(), HiCar);
            assert_eq!(guard.leases(), Leases::ALL);
            assert_eq!(guard.acquire(CarPlay), Err(GuardError::Busy(HiCar)));
            guard.release(HiCar, CLEAN).unwrap();
            guard.acquire(CarPlay).unwrap();
        }
    }
}
