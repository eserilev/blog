import LogbookCore.Funs
open Aeneas Aeneas.Std Result logbook_core

/-! Route access (spec 7.6): T16, with T12 (no panic) built in. -/

namespace Logbook

/-- T16 + T12: `authorize` gives 401 exactly for an owner route without a valid
session, and for an agent route without a valid session or the agent token. -/
theorem authorize_spec (a : access.Access) (s : access.SessionState) :
    access.authorize a s ⦃ d => (d = .Unauthorized ↔
      (a = .Owner ∧ s ≠ .Valid) ∨ (a = .Agent ∧ s ≠ .Valid ∧ s ≠ .AgentToken)) ⦄ := by
  unfold access.authorize
  cases a <;> cases s <;> simp

/-- T16: an owner route allows a request only with a valid session. -/
theorem authorize_owner (s : access.SessionState) :
    access.authorize .Owner s ⦃ d => (d = .Allow ↔ s = .Valid) ⦄ := by
  unfold access.authorize
  cases s <;> simp

/-- T16: the agent token never opens an owner route. -/
theorem authorize_agent_token_not_owner :
    access.authorize .Owner .AgentToken ⦃ d => d = .Unauthorized ⦄ := by
  unfold access.authorize
  simp

/-- T16: an agent route allows a request only with a valid session or the agent
token. -/
theorem authorize_agent (s : access.SessionState) :
    access.authorize .Agent s ⦃ d => (d = .Allow ↔ s = .Valid ∨ s = .AgentToken) ⦄ := by
  unfold access.authorize
  cases s <;> simp

/-- T16: a public, session, or sign-in route never gives 401, for every session state. -/
theorem authorize_not_owner (a : access.Access) (s : access.SessionState)
    (h : a ≠ .Owner) (h' : a ≠ .Agent) : access.authorize a s ⦃ d => d = .Allow ⦄ := by
  unfold access.authorize
  cases a <;> cases s <;> simp_all

end Logbook
