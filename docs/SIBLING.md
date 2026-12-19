# Sibling note: ClinicDesk is a desktop operations companion, not a third records system

**Recorded 2026-12-19 by the fleet's integration plan (P2-20). Owner: DR SOHIL MOMIN.**
**Status: decided — sibling. Re-open only with an ADR.**

## The question

`ClinicDesk` was created on 2026-12-18, after the plan's sweep, and the plan had already decided
one clinic question: `HHMSPHARMA` is a **sibling** of `HMS`, not a fork to absorb (`HHMSPHARMA
docs/DECISION-SIBLING.md`, P2-14). A third clinic repository raised the same question again, and
the answer is not automatically the same.

## What ClinicDesk actually is

| Capability | What it does |
|---|---|
| `clinicdesk preflight` | probes Windows essentials — `mpssvc`, `WlanSvc`, `Audiosrv`, `Spooler` — before a session starts |
| `vault backup` / `list` / `restore` | **FIPS SHA-256** delta backups of a source directory, into a vault with a manifest |
| desk register | appointments and slots per `centre` namespace, in local SQLite under `%LOCALAPPDATA%` |
| `session`, `launch` | focus sessions and an app launcher, optionally driving **WinForge's** Focus Mode |

Read that list again: **there is no patient record, no prescription, no billing, no clinical
note.** It is the software that makes a *desk* work — is the machine healthy, is the data backed
up, what is the slot, keep the receptionist focused — not the software that holds a case.

## The decision

**Sibling, and specifically a desktop operations companion.** It is not a third records system,
so it does not compete with `HMS` or `HHMSPHARMA` at all; it sits underneath both, and could be
used by a clinic that runs either — or by one that runs neither.

| Axis | ClinicDesk | HMS | HHMSPHARMA |
|---|---|---|---|
| Holds clinical records | **no** | yes | yes |
| Billing / pharmacy | no | yes | yes (pharmacy) |
| Health/backup/focus of the *machine* | **yes** | no | no |
| Runs where | Windows desktop, localhost | LAN server + browser | LAN server + Tkinter desktop |

## What this commits us to

1. **No merge into HMS or HHMSPHARMA.** There is nothing to merge: the intersection is empty by
   design, and a merge would put a Windows service-prober inside a clinical record system.
2. **One declared cross-repo dependency, and it must stay optional.** `ClinicDesk` calls
   `winforge focus on`. That is a real dependency on another repository in this fleet, so it is
   declared here, it must degrade to a sentence when WinForge is absent, and it must never become
   the reason a clinic cannot start its desk.
3. **The backup vault is the interesting part.** A SHA-256 delta vault with a manifest is the same
   shape the fleet wants for `dumps` and for audit evidence. If a second repository needs one, it
   comes from here rather than being written again.

## What would change this decision

A patient record appearing in this repository's SQLite — at which point it becomes a third records
system and the P2-14 question has to be asked again, with the same four axes.
