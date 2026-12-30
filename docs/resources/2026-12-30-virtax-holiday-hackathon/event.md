# Event Specification — virtax Holiday Hackathon

- **Extracted:** 2026-12-30
- **Primary Sources:**
  - Hackathon Portal: `https://virtax.dev/hackathon/` (fetched 2026-12-30 via Antigravity `browser` subagent)
  - Submission Portal: `https://virtax.dev/hackathon/submit/` (fetched 2026-12-30 via Antigravity `browser` subagent)

---

## 1. Event Overview & Absolute Deadlines

- **Event Name:** `virtax holiday hackathon: 21 December to 2 January` (`Hackathon: win $15k`)
- **Organizer:** `Azin Tech Operating Company B.V., the company behind boxd and virtax.`
- **Format:** Online, solo or team of **1 to 4 people**
- **Registration Opens:** `21 December 2026` (remains `Open until 2 January at 23:59 CET.`)
- **Absolute Submission Deadline:** **`2 January 2027 at 23:59 CET`** (`2027-01-02T22:59:00Z`)
- **Resubmission Policy:** *"A team can hand in again until the deadline; the last hand-in counts."*

---

## 2. Prize Breakdown & Payout Terms

- **Total Prize Pool:** **`$15,000`** (`$15k in prize money`)

| Rank | Prize |
|---|---|
| **FIRST** | **`$10,000`** |
| **SECOND** | **`$3,000`** |
| **THIRD** | **`$2,000`** |

- **Verbatim Payout Rule (Full Rule #7):**
  > `Prizes. $10,000, $3,000 and $2,000, one prize per team, paid by bank transfer to the team's contact within 30 days after the team replies to us. Winners have 14 days to reply. The team shares the prize as it agrees. Taxes on a prize are for the winners.`

---

## 3. Judging Criteria & Weights (Verbatim)

- **Published Numeric Weights / Percentages:** **NONE.** Neither `https://virtax.dev/hackathon/` nor `https://virtax.dev/hackathon/submit/` publishes percentage weights or a numerical scoring rubric.
- **Verbatim Judging Section (`How we judge.`):**
  > `We build infrastructure, so we look at what you built on virtax and how it works under the hood. The prizes go to the engineering. A polished pitch or presentation are nice to have, but won't dramatically change the result.`
  >
  > `Send a video of up to three minutes so we can see it run. A screen recording is fine.`
- **Verbatim Full Rule #6 (`Judging.`):**
  > `Judging. The virtax team judges the technology: what an entry does with virtax, how hard the problem is and how well it is built. Not the presentation or the business idea. We may ask to see an entry run. Our decision is final.`

**Key Signal for Planning:** Pure engineering depth wins. Judges explicitly evaluate (1) **what an entry does with virtax**, (2) **how hard the problem is**, and (3) **how well it is built**, and explicitly warn **"We may ask to see an entry run."**

---

## 4. Full Rules & FAQs (Verbatim)

### All 11 Official Rules (`https://virtax.dev/hackathon/#rules`)
1. `Organizer. Azin Tech Operating Company B.V., the company behind boxd and virtax.`
2. `Dates. Registration opens on 21 December 2026. Submissions close on 2 January 2027 at 23:59 CET.`
3. `Who can enter. People aged 18 or older, alone or in a team of up to four, each on one team. Employees and contractors of boxd, and the people they live with, may build but cannot win. Entries from places where a prize cannot lawfully be paid are not eligible.`
4. `Entries. Built during the hackathon and running on virtax. Earlier code is allowed if the README says what was made during the hackathon. Third-party code is allowed under its own license. Entries must be lawful and must not harm others.`
5. `Hand-in. Before the deadline, a member of the team sends a public repository with a README (what it does, how to run it, what is new) and a video of three minutes or less, through the form at virtax.dev/hackathon/submit. A team can hand in again until the deadline; the last hand-in counts.`
6. `Judging. The virtax team judges the technology: what an entry does with virtax, how hard the problem is and how well it is built. Not the presentation or the business idea. We may ask to see an entry run. Our decision is final.`
7. `Prizes. $10,000, $3,000 and $2,000, one prize per team, paid by bank transfer to the team's contact within 30 days after the team replies to us. Winners have 14 days to reply. The team shares the prize as it agrees. Taxes on a prize are for the winners.`
8. `Your work. You keep every right to what you build. By entering you let us show its name, description, screenshots and video in posts about the hackathon.`
9. `Conduct. The code of conduct of the virtax repository applies on the Discord and to every entry. We may disqualify an entry or a team that breaks these rules.`
10. `Your data. We use what you give us to run the hackathon and pay prizes, and delete it three months after the winners are announced, unless you asked for news about virtax.`
11. `Changes and law. We may change these rules if we must, and say so on this page. Dutch law applies; the courts of Amsterdam decide disputes.`

### Official FAQs (Verbatim)
- **`Do I need my own server?`**
  > `Yes. virtax needs a Linux server, x86-64 or arm64, with KVM and a kernel of 6.17 or later. One server is enough, and the docs explain how to try virtax on one server.` (Link: `https://docs.virtax.dev/setup/one-server` → redirects to `https://docs.virtax.dev/setup/install/one-server`)
- **`Do I need a license for the hackathon?`**
  > `No. A hackathon entry is not commercial use, and any company can evaluate virtax for 30 days, which is longer than the hackathon runs. A cluster runs without a license key. After the hackathon, virtax stays free for individuals, homelabs, research, non-profits, schools and government institutions, and companies under 25 people and $10M revenue.` (Link: `https://virtax.dev/license/`)
- **`Something breaks. Where do I go?`**
  > `Post it in #virtax-bugs on the boxd Discord: what you ran, what you expected and the full error. We help you resolve it there as soon as we can.` (Link: `https://discord.gg/ka46ermEUB`)
- **`Can I use code I wrote before?`**
  > `Yes, if your README says what you built during the hackathon.`
- **`Who owns what I build?`**
  > `You do, under any license you choose.` *(Note: Full Rule #5 requires a **public repository** at hand-in.)*

---

## 5. Mandatory Pre-Submission Gates (Registration, Discord, GitHub Star)

From `https://virtax.dev/hackathon/#register` (`Register your team.`, open until `2 January at 23:59 CET`):

1. **Join boxd Discord (`#virtax-hackathon`):**
   - URL: `https://discord.gg/ka46ermEUB`
   - Verbatim requirement: *"Every member joins #virtax-hackathon on the boxd Discord. It is required: questions are answered there, and install problems and bugs go in #virtax-bugs."*
2. **Star `boxd-sh/virtax` on GitHub:**
   - URL: `https://github.com/boxd-sh/virtax`
   - Verbatim requirement: *"Star the repo on GitHub to verify you are a human."*
3. **Register Team Form (`#register`, `<form class="rgform" novalidate="">`):**

| # | Field / Control | Exact Label / Aria | Input Type | Constraints / Helper Text | Required / Optional |
|---|---|---|---|---|---|
| 1 | Team name | `Team name` (`#hk-team`) | `<input type="text">` | `maxlength="60"`, `autocorrect="off"` | Required in UI (JS-validated) |
| 2 | Members (`1 to 4`) | Legend `Members 1 to 4`; button `+ Add a member` | `<fieldset>` | First member tagged `Contact` | `1 to 4` |
| 2a | Contact: name | `aria-label="Contact: name"`, placeholder `Name` | `<input type="text">` | `autocomplete="name"` | Required in UI (JS-validated) |
| 2b | Contact: email | `aria-label="Contact: email"`, placeholder `Email` | `<input type="email">` | `autocomplete="email"` | Required in UI (JS-validated) |
| 2c | Contact: GitHub user | `aria-label="Contact: GitHub user"`, placeholder `GitHub user` | `<input type="text">` | `required=""` attribute explicitly set | **Required (DOM + UI)** |
| 3 | Contact's country | `Contact's country` (`#hk-country`) | `<input type="text">` | Helper: `We need it to pay a prize.` | Required in UI (JS-validated) |
| 4 | Rules & privacy | `We agree to the rules and boxd's privacy notice.` | `<input type="checkbox">` | Links `#rules` and `https://boxd.sh/privacy` | Required in UI |
| 5 | Newsletter | `Send me news about virtax after the hackathon.` | `<input type="checkbox">` | Class `rgcheck hk-quiet` | Optional |
| 6 | Honeypot (hidden) | `aria-hidden="true"` `.rgtrap` | `<input type="text" name="referral">` | Offscreen anti-spam trap (do NOT fill) | Hidden |
| 7 | Submit | `Register team` | `<button type="submit">` | — | — |

---

## 6. Submission Form Specification (`https://virtax.dev/hackathon/submit/`)

- **Heading:** `Hand in your entry.` (`HAND-IN`)
- **Instructions:** `Open until 2 January at 23:59 CET. You can hand in again until then; the last one counts.`
- **Auth / Login:** **None** (public form; matches team by `Team name` + `Your email`).
- **CAPTCHA:** **None** (only an offscreen `.rgtrap` honeypot `<input name="referral">`).
- **Form Element:** `<form class="rgform" novalidate="">` (client-side JS validation; no HTML `required` attributes in DOM; only `Demo` is explicitly labeled `optional`).

| # | Exact Label | DOM ID & Control | Placeholder | Helper Text (Verbatim) | Constraints | Required / Optional |
|---|---|---|---|---|---|---|
| 1 | `Team name` | `#hs-team` `<input type="text">` | *(none)* | `As you registered it.` | `maxlength="60"` | Required (UI) |
| 2 | `Your email` | `#hs-email` `<input type="email">` | *(none)* | `The email of any member of the team.` | `maxlength="120"` | Required (UI) |
| 3 | `Code` | `#hs-repo` `<input type="url">` | `https://github.com/…` | `A public repository with a README: what it does, how to run it, what is new.` | `maxlength="400"` | Required (UI) |
| 4 | `Video` | `#hs-video` `<input type="url">` | `https://…` | `Three minutes or less, showing it run. A screen recording is fine. YouTube, Loom or a file link we can open.` | `maxlength="400"` | Required (UI) |
| 5 | `Demo optional` | `#hs-demo` `<input type="url">` | `https://…` | *(none)* | `maxlength="400"` | **Explicitly `optional`** |
| 6 | `What you built` | `#hs-about` `<textarea>` | *(none)* | `A few sentences: what it does, and how it uses virtax under the hood.` | `rows="7"`, `maxlength="3000"` | Required (UI) |
| 7 | *(hidden honeypot)* | `name="referral"` `<input type="text">` | *(none)* | Offscreen `.rgtrap` (`aria-hidden="true"`) | Leave blank | Hidden |
| 8 | `Hand in` | `<button class="btn solid" type="submit">` | — | — | — | Submit |

**Mandatory README Checklist (from Full Rule #5 & `#hs-repo` helper):**
1. What it does
2. How to run it (on virtax)
3. What is new (what was built during the hackathon vs any prior code)
