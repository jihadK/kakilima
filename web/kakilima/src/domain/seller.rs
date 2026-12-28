//! Seller verification state machine (STATUS_FLOW §4, PLAN-01 §4.1 V1..V7) and the seller enums
//! shown with their STATUS_FLOW §6 labels.
//!
//! There are exactly four statuses. A draft of the self-registration form lives only on the phone
//! (H08), and "perbaiki" is transition V5, not a status.

/// `tbm_seller_profiles.verification_status`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VerificationStatus {
    MenungguVerifikasi,
    Terverifikasi,
    Ditolak,
    Nonaktif,
}

impl VerificationStatus {
    pub const ALL: [Self; 4] = [
        Self::MenungguVerifikasi,
        Self::Terverifikasi,
        Self::Ditolak,
        Self::Nonaktif,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::MenungguVerifikasi => "MENUNGGU_VERIFIKASI",
            Self::Terverifikasi => "TERVERIFIKASI",
            Self::Ditolak => "DITOLAK",
            Self::Nonaktif => "NONAKTIF",
        }
    }

    /// `verification_label` (STATUS_FLOW §6).
    pub fn label(self) -> &'static str {
        match self {
            Self::MenungguVerifikasi => "Menunggu Verifikasi",
            Self::Terverifikasi => "Terverifikasi",
            Self::Ditolak => "Ditolak",
            Self::Nonaktif => "Nonaktif",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.code() == code)
    }

    /// BR-LOK-05 / E04 `can_start_selling`.
    pub fn can_start_selling(self) -> bool {
        self == Self::Terverifikasi
    }

    /// AT-06: the seller may edit registration data through E08 only while waiting or rejected.
    pub fn seller_can_edit_registration(self) -> bool {
        matches!(self, Self::MenungguVerifikasi | Self::Ditolak)
    }
}

/// `tbm_seller_profiles.registration_channel` (BR-AKN-01).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RegistrationChannel {
    /// Path A: registered by Admin, verified at once (V1).
    Admin,
    /// Path B: self-registered in the merchant app, waits for Admin (V2).
    Mandiri,
}

impl RegistrationChannel {
    pub fn code(self) -> &'static str {
        match self {
            Self::Admin => "ADMIN",
            Self::Mandiri => "MANDIRI",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "ADMIN" => Some(Self::Admin),
            "MANDIRI" => Some(Self::Mandiri),
            _ => None,
        }
    }

    /// The creating transition for this channel.
    pub fn registration_action(self) -> Action {
        match self {
            Self::Admin => Action::RegisterByAdmin,
            Self::Mandiri => Action::SelfRegister,
        }
    }
}

/// E04 `seller.show_welcome` (AT-22): path A sellers see the welcome card until E20 is called.
pub fn show_welcome(channel: RegistrationChannel, welcome_seen: bool) -> bool {
    channel == RegistrationChannel::Admin && !welcome_seen
}

/// `tbm_seller_profiles.seller_type` (AT-13).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SellerType {
    Keliling,
    Mangkal,
    Keduanya,
}

impl SellerType {
    pub const ALL: [Self; 3] = [Self::Keliling, Self::Mangkal, Self::Keduanya];

    pub fn code(self) -> &'static str {
        match self {
            Self::Keliling => "KELILING",
            Self::Mangkal => "MANGKAL",
            Self::Keduanya => "KEDUANYA",
        }
    }

    /// `seller_type_label`, as in the W04 choices (§6.3).
    pub fn label(self) -> &'static str {
        match self {
            Self::Keliling => "Keliling",
            Self::Mangkal => "Mangkal",
            Self::Keduanya => "Keliling & Mangkal",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.code() == code)
    }
}

/// `tbm_seller_profiles.selling_status` (STATUS_FLOW §3). Transitions belong to PLAN-02; PLAN-01
/// only needs the labels and forcing `OFFLINE` on V6.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SellingStatus {
    #[default]
    Offline,
    Berjualan,
    Istirahat,
}

impl SellingStatus {
    pub fn code(self) -> &'static str {
        match self {
            Self::Offline => "OFFLINE",
            Self::Berjualan => "BERJUALAN",
            Self::Istirahat => "ISTIRAHAT",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Offline => "Tidak Berjualan",
            Self::Berjualan => "Sedang Berjualan",
            Self::Istirahat => "Istirahat",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        [Self::Offline, Self::Berjualan, Self::Istirahat]
            .into_iter()
            .find(|status| status.code() == code)
    }
}

/// `tbh_seller_verification_histories.actor_type`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Actor {
    Admin,
    Pedagang,
    Sistem,
}

impl Actor {
    pub fn code(self) -> &'static str {
        match self {
            Self::Admin => "ADMIN",
            Self::Pedagang => "PEDAGANG",
            Self::Sistem => "SISTEM",
        }
    }
}

/// What someone asks to do with a seller profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    RegisterByAdmin,
    SelfRegister,
    Approve,
    Reject,
    Resubmit,
    Deactivate,
    Reactivate,
}

/// V1..V7 (PLAN-01 §4.1), the `transition_code` written to the history table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransitionCode {
    V1,
    V2,
    V3,
    V4,
    V5,
    V6,
    V7,
}

impl TransitionCode {
    pub fn code(self) -> &'static str {
        match self {
            Self::V1 => "V1",
            Self::V2 => "V2",
            Self::V3 => "V3",
            Self::V4 => "V4",
            Self::V5 => "V5",
            Self::V6 => "V6",
            Self::V7 => "V7",
        }
    }
}

/// A reason chosen from `tbm_reason_options` plus an optional Admin note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reason<'a> {
    pub code: &'a str,
    pub note: Option<&'a str>,
}

/// Maximum length of `status_note` / history `note` (`varchar(255)`).
pub const NOTE_MAX_CHARS: usize = 255;

/// The reason group an action must pick from (§6.4), if any.
pub fn reason_group(action: Action) -> Option<&'static str> {
    match action {
        Action::Reject => Some("VERIFIKASI_TOLAK"),
        Action::Deactivate => Some("PEDAGANG_NONAKTIF"),
        _ => None,
    }
}

/// A transition that passed every check; the caller writes it and its history row in one
/// database transaction, guarded by the `from` status (`… WHERE verification_status = :from`) so
/// two Admins acting at once cannot both succeed (U42).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transition<'a> {
    pub code: TransitionCode,
    pub from: Option<VerificationStatus>,
    pub to: VerificationStatus,
    pub actor: Actor,
    pub reason: Option<Reason<'a>>,
}

impl Transition<'_> {
    /// V6 stops any running session (BR-AKN-02).
    pub fn forces_offline(&self) -> bool {
        self.code == TransitionCode::V6
    }

    /// `tbr_notifications.kind` sent to the seller's merchant app (§8.3).
    pub fn push_kind(&self) -> Option<&'static str> {
        match self.code {
            TransitionCode::V3 => Some("VERIFIKASI_DISETUJUI"),
            TransitionCode::V4 => Some("VERIFIKASI_DITOLAK"),
            TransitionCode::V6 => Some("PEDAGANG_DINONAKTIFKAN"),
            TransitionCode::V7 => Some("PEDAGANG_DIAKTIFKAN"),
            TransitionCode::V1 | TransitionCode::V2 | TransitionCode::V5 => None,
        }
    }

    /// V2 and V5 set `submitted_at` (queue order); V1 and V3 set `verified_at` / `verified_by`.
    pub fn sets_submitted_at(&self) -> bool {
        matches!(self.code, TransitionCode::V2 | TransitionCode::V5)
    }

    pub fn sets_verified_at(&self) -> bool {
        matches!(self.code, TransitionCode::V1 | TransitionCode::V3)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TransitionError {
    /// 409 `TRANSISI_TIDAK_SAH`
    #[error("transition not allowed from the current status")]
    NotAllowed,
    /// 403 `TIDAK_DIIZINKAN`: the transition exists but this actor may not perform it.
    #[error("actor may not perform this transition")]
    WrongActor,
    /// 422: V4/V6 need a reason code.
    #[error("a reason is required")]
    ReasonRequired,
    /// 422: reasons are only taken where §4.1 asks for them.
    #[error("this transition takes no reason")]
    ReasonNotExpected,
    /// 422: note longer than 255 characters.
    #[error("note is too long")]
    NoteTooLong,
}

impl TransitionError {
    pub fn code(self) -> &'static str {
        match self {
            Self::NotAllowed => "TRANSISI_TIDAK_SAH",
            Self::WrongActor => "TIDAK_DIIZINKAN",
            Self::ReasonRequired | Self::ReasonNotExpected | Self::NoteTooLong => "DATA_TIDAK_VALID",
        }
    }

    pub fn status(self) -> u16 {
        match self {
            Self::NotAllowed => 409,
            Self::WrongActor => 403,
            Self::ReasonRequired | Self::ReasonNotExpected | Self::NoteTooLong => 422,
        }
    }
}

/// The only place that decides seller verification transitions. `from` is `None` while the user
/// has no seller profile yet. `reason.code` must also exist (and be active) in the action's
/// [`reason_group`]; that lookup is the caller's.
pub fn transition<'a>(
    from: Option<VerificationStatus>,
    action: Action,
    actor: Actor,
    reason: Option<Reason<'a>>,
) -> Result<Transition<'a>, TransitionError> {
    use Action as A;
    use VerificationStatus as S;

    let (code, to, allowed_actor) = match (from, action) {
        (None, A::RegisterByAdmin) => (TransitionCode::V1, S::Terverifikasi, Actor::Admin),
        (None, A::SelfRegister) => (TransitionCode::V2, S::MenungguVerifikasi, Actor::Pedagang),
        (Some(S::MenungguVerifikasi), A::Approve) => (TransitionCode::V3, S::Terverifikasi, Actor::Admin),
        (Some(S::MenungguVerifikasi), A::Reject) => (TransitionCode::V4, S::Ditolak, Actor::Admin),
        (Some(S::Ditolak), A::Resubmit) => (TransitionCode::V5, S::MenungguVerifikasi, Actor::Pedagang),
        (Some(S::Terverifikasi), A::Deactivate) => (TransitionCode::V6, S::Nonaktif, Actor::Admin),
        (Some(S::Nonaktif), A::Reactivate) => (TransitionCode::V7, S::Terverifikasi, Actor::Admin),
        _ => return Err(TransitionError::NotAllowed),
    };

    if actor != allowed_actor {
        return Err(TransitionError::WrongActor);
    }

    let reason = match (reason_group(action), reason) {
        (Some(_), None) => return Err(TransitionError::ReasonRequired),
        (Some(_), Some(reason)) if reason.code.trim().is_empty() => return Err(TransitionError::ReasonRequired),
        (Some(_), Some(reason)) => Some(check_note(reason)?),
        (None, Some(_)) => return Err(TransitionError::ReasonNotExpected),
        (None, None) => None,
    };

    Ok(Transition {
        code,
        from,
        to,
        actor,
        reason,
    })
}

fn check_note(reason: Reason<'_>) -> Result<Reason<'_>, TransitionError> {
    let note = reason.note.map(str::trim).filter(|note| !note.is_empty());
    if note.is_some_and(|note| note.chars().count() > NOTE_MAX_CHARS) {
        return Err(TransitionError::NoteTooLong);
    }

    Ok(Reason {
        code: reason.code.trim(),
        note,
    })
}

/// What E08 does for the current status (AT-06): edit in place while waiting, resubmit (V5) when
/// rejected, refuse (409) once verified or deactivated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationUpdate {
    EditInPlace,
    Resubmit,
}

pub fn registration_update(status: VerificationStatus) -> Result<RegistrationUpdate, TransitionError> {
    match status {
        VerificationStatus::MenungguVerifikasi => Ok(RegistrationUpdate::EditInPlace),
        VerificationStatus::Ditolak => Ok(RegistrationUpdate::Resubmit),
        VerificationStatus::Terverifikasi | VerificationStatus::Nonaktif => Err(TransitionError::NotAllowed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use Action as A;
    use VerificationStatus as S;

    const ACTIONS: [Action; 7] = [
        A::RegisterByAdmin,
        A::SelfRegister,
        A::Approve,
        A::Reject,
        A::Resubmit,
        A::Deactivate,
        A::Reactivate,
    ];

    fn reason(code: &str) -> Option<Reason<'_>> {
        Some(Reason { code, note: None })
    }

    fn actor_for(action: Action) -> Actor {
        match action {
            A::SelfRegister | A::Resubmit => Actor::Pedagang,
            _ => Actor::Admin,
        }
    }

    fn reason_for(action: Action) -> Option<Reason<'static>> {
        reason_group(action).map(|_| Reason {
            code: "LAINNYA",
            note: None,
        })
    }

    #[test]
    fn the_seven_documented_transitions_are_allowed() {
        let expected = [
            (None, A::RegisterByAdmin, TransitionCode::V1, S::Terverifikasi),
            (None, A::SelfRegister, TransitionCode::V2, S::MenungguVerifikasi),
            (
                Some(S::MenungguVerifikasi),
                A::Approve,
                TransitionCode::V3,
                S::Terverifikasi,
            ),
            (Some(S::MenungguVerifikasi), A::Reject, TransitionCode::V4, S::Ditolak),
            (Some(S::Ditolak), A::Resubmit, TransitionCode::V5, S::MenungguVerifikasi),
            (Some(S::Terverifikasi), A::Deactivate, TransitionCode::V6, S::Nonaktif),
            (Some(S::Nonaktif), A::Reactivate, TransitionCode::V7, S::Terverifikasi),
        ];

        for (from, action, code, to) in expected {
            let t = transition(from, action, actor_for(action), reason_for(action)).unwrap();
            assert_eq!((t.code, t.from, t.to), (code, from, to), "{action:?}");
        }
    }

    #[test]
    fn every_other_combination_is_rejected_with_409() {
        let froms = [
            None,
            Some(S::MenungguVerifikasi),
            Some(S::Terverifikasi),
            Some(S::Ditolak),
            Some(S::Nonaktif),
        ];
        let mut allowed = 0;
        for from in froms {
            for action in ACTIONS {
                match transition(from, action, actor_for(action), reason_for(action)) {
                    Ok(_) => allowed += 1,
                    Err(error) => {
                        assert_eq!(error, TransitionError::NotAllowed, "{from:?} {action:?}");
                        assert_eq!((error.status(), error.code()), (409, "TRANSISI_TIDAK_SAH"));
                    }
                }
            }
        }
        assert_eq!(allowed, 7);
    }

    #[test]
    fn specific_illegal_moves_from_the_test_plan() {
        // U39: approving a deactivated seller; U30: registering twice; U38: E08 after approval.
        assert_eq!(
            transition(Some(S::Nonaktif), A::Approve, Actor::Admin, None),
            Err(TransitionError::NotAllowed)
        );
        assert_eq!(
            transition(Some(S::MenungguVerifikasi), A::SelfRegister, Actor::Pedagang, None),
            Err(TransitionError::NotAllowed)
        );
        assert_eq!(registration_update(S::Terverifikasi), Err(TransitionError::NotAllowed));
        assert_eq!(registration_update(S::Nonaktif), Err(TransitionError::NotAllowed));
    }

    #[test]
    fn sellers_cannot_perform_admin_transitions_and_vice_versa() {
        let error = transition(Some(S::MenungguVerifikasi), A::Approve, Actor::Pedagang, None).unwrap_err();
        assert_eq!((error, error.status()), (TransitionError::WrongActor, 403));
        assert_eq!(
            transition(Some(S::Ditolak), A::Resubmit, Actor::Admin, None),
            Err(TransitionError::WrongActor)
        );
        assert_eq!(
            transition(None, A::RegisterByAdmin, Actor::Sistem, None),
            Err(TransitionError::WrongActor)
        );
    }

    #[test]
    fn rejecting_and_deactivating_need_a_reason() {
        for (from, action) in [(S::MenungguVerifikasi, A::Reject), (S::Terverifikasi, A::Deactivate)] {
            assert_eq!(
                transition(Some(from), action, Actor::Admin, None),
                Err(TransitionError::ReasonRequired)
            );
            assert_eq!(
                transition(Some(from), action, Actor::Admin, reason("  ")),
                Err(TransitionError::ReasonRequired)
            );
        }
    }

    #[test]
    fn reasons_are_trimmed_and_empty_notes_dropped() {
        let t = transition(
            Some(S::MenungguVerifikasi),
            A::Reject,
            Actor::Admin,
            Some(Reason {
                code: " FOTO_KTP_TIDAK_JELAS ",
                note: Some("  "),
            }),
        )
        .unwrap();
        assert_eq!(
            t.reason,
            Some(Reason {
                code: "FOTO_KTP_TIDAK_JELAS",
                note: None
            })
        );
    }

    #[test]
    fn notes_are_limited_to_255_characters() {
        let ok = "é".repeat(255);
        let long = "é".repeat(256);
        let attempt = |note: &str| {
            transition(
                Some(S::Terverifikasi),
                A::Deactivate,
                Actor::Admin,
                Some(Reason {
                    code: "MELANGGAR_ATURAN",
                    note: Some(note),
                }),
            )
            .map(|_| ())
        };
        assert!(attempt(&ok).is_ok());
        assert_eq!(attempt(&long), Err(TransitionError::NoteTooLong));
    }

    #[test]
    fn transitions_without_a_reason_refuse_one() {
        assert_eq!(
            transition(Some(S::MenungguVerifikasi), A::Approve, Actor::Admin, reason("LAINNYA")),
            Err(TransitionError::ReasonNotExpected)
        );
    }

    #[test]
    fn reason_groups_follow_the_seed() {
        assert_eq!(reason_group(A::Reject), Some("VERIFIKASI_TOLAK"));
        assert_eq!(reason_group(A::Deactivate), Some("PEDAGANG_NONAKTIF"));
        assert_eq!(reason_group(A::Approve), None);
    }

    #[test]
    fn transition_effects_match_the_plan() {
        let v6 = transition(Some(S::Terverifikasi), A::Deactivate, Actor::Admin, reason("LAINNYA")).unwrap();
        assert!(v6.forces_offline());
        assert_eq!(v6.push_kind(), Some("PEDAGANG_DINONAKTIFKAN"));

        let v3 = transition(Some(S::MenungguVerifikasi), A::Approve, Actor::Admin, None).unwrap();
        assert!(!v3.forces_offline() && v3.sets_verified_at());
        assert_eq!(v3.push_kind(), Some("VERIFIKASI_DISETUJUI"));

        let v5 = transition(Some(S::Ditolak), A::Resubmit, Actor::Pedagang, None).unwrap();
        assert!(v5.sets_submitted_at() && v5.push_kind().is_none());

        let v1 = transition(None, A::RegisterByAdmin, Actor::Admin, None).unwrap();
        assert!(v1.sets_verified_at() && !v1.sets_submitted_at() && v1.push_kind().is_none());
    }

    #[test]
    fn e08_edits_in_place_while_waiting_and_resubmits_when_rejected() {
        assert_eq!(
            registration_update(S::MenungguVerifikasi),
            Ok(RegistrationUpdate::EditInPlace)
        );
        assert_eq!(registration_update(S::Ditolak), Ok(RegistrationUpdate::Resubmit));
        for status in S::ALL {
            assert_eq!(
                status.seller_can_edit_registration(),
                registration_update(status).is_ok()
            );
        }
    }

    #[test]
    fn channels_choose_the_initial_status() {
        let admin = RegistrationChannel::Admin.registration_action();
        let self_reg = RegistrationChannel::Mandiri.registration_action();
        assert_eq!(
            transition(None, admin, Actor::Admin, None).unwrap().to,
            S::Terverifikasi
        );
        assert_eq!(
            transition(None, self_reg, Actor::Pedagang, None).unwrap().to,
            S::MenungguVerifikasi
        );
    }

    #[test]
    fn only_verified_sellers_can_start_selling() {
        for status in S::ALL {
            assert_eq!(status.can_start_selling(), status == S::Terverifikasi);
        }
    }

    #[test]
    fn welcome_card_is_for_unseen_path_a_sellers_only() {
        assert!(show_welcome(RegistrationChannel::Admin, false));
        assert!(!show_welcome(RegistrationChannel::Admin, true));
        assert!(!show_welcome(RegistrationChannel::Mandiri, false));
    }

    #[test]
    fn codes_and_labels_match_status_flow() {
        for status in S::ALL {
            assert_eq!(S::parse(status.code()), Some(status));
        }
        assert_eq!(S::MenungguVerifikasi.label(), "Menunggu Verifikasi");
        assert_eq!(S::parse("DRAFT"), None);
        assert_eq!(S::parse("PERBAIKI"), None);
        assert_eq!(SellingStatus::default().label(), "Tidak Berjualan");
        assert_eq!(SellingStatus::parse("BERJUALAN"), Some(SellingStatus::Berjualan));
        assert_eq!(
            SellerType::parse("KEDUANYA").map(SellerType::label),
            Some("Keliling & Mangkal")
        );
        assert_eq!(
            RegistrationChannel::parse("MANDIRI"),
            Some(RegistrationChannel::Mandiri)
        );
        assert_eq!(Actor::Sistem.code(), "SISTEM");
        assert_eq!(TransitionCode::V7.code(), "V7");
    }
}
