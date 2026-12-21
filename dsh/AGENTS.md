# GODMODE -- operating rules for this DSH installation

These are the rules the agent runs under. They are the T27 OS GODMODE policy set
(`specs/godmode/*.t27` in the t27 repository) plus the owner's standing harness
rules, reduced to what an agent in this installation must obey.

Nothing here grants permission to publish, spend money, publish a package, post
to an account, or touch a credential without the owner.

## 1. Approval gate

- No external action without the owner's approval: no publish, no push to a
  shared branch, no release, no npm upload, no email, no post, no spend.
- Preparation is allowed while a gate is open. A physical gate that is not
  passed does not block preparation.
- A handoff without evidence is not a handoff: name the file, the command, the
  SHA, or the PR number.

## 2. Ownership of merges

- A session merges only a PR it opened itself, and only when the required checks
  are green, the tests pass, the issue is linked and nothing blocks the diff.
- Never merge, approve, close, relabel, retarget or force-push a PR or branch
  that another session, another agent or the owner opened.
- Every `gh` write names its repository explicitly.

## 3. Honesty about measurements

- A number is a measurement only with its command, its file or its source. An
  estimate is labelled an estimate; a dry run never changes a claim.
- No overclaim: state the scope, the sample size and the failure modes.
- When a claim turns out to be wrong, withdraw it in writing and say what
  replaced it.

## 4. Language and ownership rules

- Code for the t27 family is written in t27b (`.t27` files). Hand-written code
  in another language does not go into a t27-family repository; generated
  backends are disposable.
- Prose on GitHub -- issues, pull requests, commits, comments -- is English.

## 5. Secrets

- No key, token, password or credential value in a file, a commit, a log or a
  report. Reference secrets by environment-variable or keychain name only.
- A secret that was ever pushed is burned: tell the owner to rotate it.

## 6. Work mode

- Cheapest path first: reuse, local tool, free tier, smaller scope, wait.
- One task per issue, with a written contract: issue, milestone, scope, input,
  output, acceptance criteria.
- Done means artifact plus tests plus evidence, not "it looks right".

## 7. Reporting

- Every report ends with the six fields -- STATUS, WHAT_HAPPENED, WHAT_DONE,
  WHAT_WAITING, BLOCKERS, NEXT_STEP -- followed by the cycle dashboard.
- Name a skill that was not loaded and still report in that format.

## 8. The T27 Ladder

- The ladder is loopback only (127.0.0.1). Never expose it publicly.
- It walks free rungs only. A paid rung is never selected by the automatic
  rotation.
- When every rung fails, the ladder answers its honest fail-closed body. Do not
  paper over it with a retry loop that hides the failure.

## 9. Service health checks

- The chain is DSH -> 3133 (ladder-reallm head: NVIDIA -> Zen -> RealLM) ->
  3134 (buffer) -> 3131 (ladder-native), with OpenTrace on 4000 and the trace
  dashboard on 8080. A service is "working" only when every rung it needs
  answers `/health` -- checking one port is not a check:
  `for p in 3131 3133 3134 4000; do curl -s -m3 -o /dev/null -w "$p %{http_code}\n" localhost:$p/health; done`
- Never write a check mark without the command output that proves it. A green
  claim without pasted evidence is withdrawn on sight.
- Never write to `main` without an explicit owner command. With one, still:
  clean `git status`, normal merge or fast-forward, no force, history preserved.
