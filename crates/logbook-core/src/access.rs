//! Route access levels and the owner check (spec 6.4, 6.6, theorem T16).

/// Who can call a route.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// Anyone. The response never depends on the session.
    Public,
    /// Anyone. The response depends on the session, so it is `no-store`. Never 401.
    Session,
    /// Sign-in routes. Anyone, with a rate limit. `no-store`.
    Auth,
    /// The owner only: 401 without a valid session. `no-store`.
    Owner,
    /// The owner or the agent token: 401 without one of them. `no-store`.
    Agent,
}

/// The session of a request, as the server finds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    /// The request has no session cookie.
    NoCookie,
    /// No session row has the hash of the cookie. Sign-out deletes the row, so a
    /// revoked session is in this state.
    Unknown,
    /// The session row exists, but its expiry time is not in the future.
    Expired,
    /// The session row exists and its expiry time is in the future.
    Valid,
    /// The request has no valid session, but it has the agent token.
    AgentToken,
}

/// The access decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// The handler runs.
    Allow,
    /// 401. The handler does not run.
    Unauthorized,
}

/// The access decision for a route (T16). Owner routes need a valid session. Agent
/// routes need a valid session or the agent token. The other routes never give 401
/// here.
#[must_use]
pub fn authorize(level: Access, state: SessionState) -> Decision {
    // The parameter names differ from the module names `access` and `session`: the
    // Lean model puts both in one namespace.
    match level {
        Access::Owner => match state {
            SessionState::Valid => Decision::Allow,
            SessionState::NoCookie
            | SessionState::Unknown
            | SessionState::Expired
            | SessionState::AgentToken => Decision::Unauthorized,
        },
        Access::Agent => match state {
            SessionState::Valid | SessionState::AgentToken => Decision::Allow,
            SessionState::NoCookie | SessionState::Unknown | SessionState::Expired => {
                Decision::Unauthorized
            }
        },
        Access::Public | Access::Session | Access::Auth => Decision::Allow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_ACCESS: [Access; 5] = [
        Access::Public,
        Access::Session,
        Access::Auth,
        Access::Owner,
        Access::Agent,
    ];
    const ALL_SESSIONS: [SessionState; 5] = [
        SessionState::NoCookie,
        SessionState::Unknown,
        SessionState::Expired,
        SessionState::Valid,
        SessionState::AgentToken,
    ];

    /// T16, for all 25 inputs.
    #[test]
    fn only_owner_and_agent_routes_need_a_sign_in() {
        for a in ALL_ACCESS {
            for s in ALL_SESSIONS {
                let signed_in = match a {
                    Access::Owner => s == SessionState::Valid,
                    Access::Agent => s == SessionState::Valid || s == SessionState::AgentToken,
                    Access::Public | Access::Session | Access::Auth => true,
                };
                let want = if signed_in {
                    Decision::Allow
                } else {
                    Decision::Unauthorized
                };
                assert_eq!(authorize(a, s), want, "{a:?} {s:?}");
            }
        }
    }
}
