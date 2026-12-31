# Threat model

The tracker holds sensitive data: immigration dates, travel history, document scans and, with the
guided application, ID numbers. A change to it updates this page in the same PR.

## Short version

- Sealed data stays on the Mac: AES-256-GCM, key in the macOS Keychain, never in a file.
- The web page holds public facts and your exam progress. It never holds tracker data.
- paperbeaver has no server and no event log. It calls no model. Only the public website sends three
  anonymous counts ([privacy.md](privacy.md#what-the-website-counts)). The Mac app sends none.
- Agents get a redacted tracker view. Only you enter dates, trips and documents, in a terminal,
  after Touch ID or your login password.
- The guided application is different: your agent reads your answers. `citizenship show` hides the
  ID number fields and everything it does not know. `show --reveal` and `citizenship report` give
  ID numbers out only after Touch ID or your login password. This lowers the risk; it does not
  remove it (see "Not protected").

## Assets

| Id | Asset | Where |
|---|---|---|
| A1 | Fields (PR date, birth date, sign day, notes) | sealed state |
| A2 | Trips and time before PR | sealed state |
| A3 | Document scans | sealed files |
| A4 | Progress marks | sealed state |
| A5 | Data key | Keychain only |
| A6 | Official facts and questions | public, in git |
| A7 | Application answers, including UCI, SIN and passport numbers | sealed draft, versions, proofs |
| A8 | Exam progress, paperwork ticks | browser, and files you save ([privacy.md](privacy.md#progress-on-the-web-page)) |

The tracker never asks for ID numbers. The guided application does (A7).

## Where data lives

Paths are inside the data folder (default `private/`). `--user NAME` uses `users/NAME/` in it.

| What | Path | Mode |
|---|---|---|
| State | `paperwork/state.sqv` | file 600, folder 700 |
| Documents | `paperwork/files/<random id>.sqv` | 600, 700 |
| Write lock | `paperwork/state.lock`, `state.lock.break` | 600; holds a process id |
| Answers | `paperwork/citizenship/answers.sqv`, `versions/` | 600, 700 |
| Proofs | `paperwork/citizenship/proofs/<name>.sqv` | 600, 700 |
| Evidence page | `paperwork/citizenship/evidence.html`, **plain** | 600, removed after 10 minutes, or by the next command after that |

One state file holds every process. Document file names are random; real names are inside the state.

## Threats and controls

Test names are functions in `engine/tests/`.

| Id | Threat | Control | Test |
|---|---|---|---|
| T1 | Data lands in git | Data lives in ignored `private/`, sealed; tests are synthetic | `nothing_plaintext_on_disk_and_modes_are_tight` |
| T2 | Data leaves the Mac | No server, no upload code. `sources --live` only fetches public pages over HTTPS | `config_values_cannot_break_out_of_their_quotes` (`engine/src/http.rs`) |
| T3 | Data reaches logs | The engine writes no log or event. Errors do not quote typed values | `bad_input_names_the_rule_not_the_value` |
| T4 | An agent or hosted model reads tracker data | Output that is not a terminal is redacted. Day count says met, not met or not certain, never how many (a count gives away the PR date). Private verbs, `--reveal`, `--sign` and `--add-note` exit 2 without a terminal. Values are typed at prompts, so `ps` and shell history never see them. The tracker always uses the real today | `the_agent_view_is_redacted`, `the_agent_view_gives_away_no_date`, `agents_and_pipes_cannot_change_dates_try_sign_days_or_move_documents`, `private_values_are_typed_at_a_prompt_never_after_the_command`, `tests/e2e/us-03-agent-refused.sh` |
| T5 | A program fakes a terminal | Private verbs, `citizenship show --reveal` and `citizenship report` first ask macOS for Touch ID or the login password, only through `/usr/bin/swift`, started from `/` with an empty environment, so no variable and no folder of the caller picks what runs. Outside a test folder the key is read and written only through `/usr/bin/security`, and the page check runs `/usr/bin/curl` on a Mac. On Linux the page check runs the `curl` on PATH: it gets public pages only. `proof` runs only `/usr/bin/sips`. A temp data folder is no test folder when anything in its paperwork folders links out of the temp folders. `bin/paperbeaver` builds the engine from its own folder, and clears `CDPATH` and `CARGO_BUILD_TARGET`. A no or a failure shows and changes nothing | `a_terminal_with_no_owner_present_gets_exit_2_and_no_private_value`, `a_changed_tmpdir_does_not_make_a_real_folder_a_test_folder`, `a_temp_folder_that_links_to_real_files_is_not_a_test_folder`, `a_temp_folder_without_the_test_key_still_needs_the_owner`, `show_reveal_without_the_owner_shows_nothing`, `report_without_the_owner_writes_no_page`, `the_callers_environment_cannot_answer_for_the_owner`, `a_real_folder_uses_the_system_security_program`, `the_launcher_builds_from_its_own_folder_not_the_callers`, `a_test_key_that_is_not_utf8_never_reads_the_keychain`, `a_real_folder_uses_the_system_curl`, `proof_never_runs_a_sips_found_on_path`, `a_link_that_leaves_the_temp_folders_ends_the_test_home`, `a_relative_call_of_the_launcher_works_with_cdpath`, `the_launcher_clears_the_build_target_of_the_caller` |
| T6 | The web page leaks private data | The page is built from public questions and `guides.json`; it has no way to read the sealed folder. Its content security policy lets it run only its own script and blocks forms, frames, files and connections to every address except the anonymous counter. The counts hold a fixed list of fields. Not covered: links and page changes, pictures from its own folder, other sites under the same `github.io` address, and browser extensions | `tests/e2e/us-02-private.sh`, `tests/e2e/us-02-study.sh`, `tests/e2e/us-04-facts.sh` |
| T7 | Disk theft, lost backup, synced folder | Encryption; files 600. The doctor fails on links, hard links and a linked paperwork folder, and warns when the folder sits under a link | `doctor_fails_on_links_and_hard_links`, `doctor_fails_when_the_paperwork_folder_is_a_link` |
| T8 | Someone edits a sealed file | GCM tag check; format version and purpose are bound, so a swapped file fails | `a_tampered_or_swapped_file_is_refused`, `wrong_purpose_or_key_or_tamper_reads_nothing`, `opens_files_sealed_on_aes_gcm_0_10` |
| T9 | Plain copies stay behind | `attach` seals a copy and says where the original is. `export-file` writes mode 600, never over a file. `put` removes its scratch file, and the real file behind a link, after it seals the answers. If it cannot, it says so, names the plain file (keeping a link to it) and exits 1. It refuses a file in the citizenship folder, by folder identity, and a link to a sealed file. A refused or failed `put` keeps the file, mode 600, and says where it is. A failed `report` leaves no plain file. An evidence page and its temp files are removed after 10 minutes, or, if the Mac restarts or the timer is stopped, by the next command after that. With no way to start that timer, the page is removed at once | `put_seals_owner_answers_and_removes_its_scratch_file`, `put_refuses_unknown_keys_and_wrong_shapes_without_the_value`, `put_keeps_the_scratch_file_when_the_vault_cannot_open`, `put_refuses_a_folder_and_leaves_its_mode`, `put_through_a_link_removes_the_real_file_too`, `put_says_when_it_cannot_delete_the_scratch_file`, `put_keeps_the_link_and_names_the_real_file_that_stays`, `put_refuses_the_citizenship_folder_under_its_other_spelling`, `put_says_a_link_to_a_sealed_copy_is_already_sealed`, `an_old_evidence_page_is_removed_by_the_next_run`, `template_never_writes_over_a_file`, `a_report_that_fails_leaves_no_plain_file`, `the_next_command_removes_an_old_temp_page`, `the_page_never_lives_longer_than_10_minutes`, `a_timer_that_cannot_start_removes_the_page` |
| T10 | Judges or `show` give out an ID number | `screen` and `collect` print key names and results, not values. `screen` compares one value per ID number field in each call. `show` prints only listed fields in their listed forms; `put` refuses others. The mark that tells a collected value from an edited one is keyed with the vault key | `a_screen_field_that_differs_exits_1_and_never_echoes`, `collect_all_fills_95_percent_sealed_and_prints_no_canary`, `screen_takes_one_value_per_id_number`, `show_hides_what_it_does_not_know`, `put_refuses_unknown_keys_and_wrong_shapes_without_the_value`, `a_stored_mark_cannot_be_guessed_without_the_key` |
| T11 | An agent acts with legal effect | No command signs in, pays, signs or submits; skills forbid it | `evals/cases/` (graded by hand) |
| T12 | Wrong or stale facts | Each fact has an official URL, a quote and a date. `sources --live` flags a missing quote; a PDF shows as MANUAL | `every_requirement_cites_an_official_page_a_quote_and_a_day`, `sources_live_flags_a_page_that_no_longer_says_what_we_cite`, `sources_live_lists_a_pdf_to_check_by_hand` |
| T13 | The key shows in the process list | Written through `security -i` on stdin | `write_command_never_replaces_an_item` (checks the command text) |
| T14 | A Keychain glitch replaces the key | A new key only when `security` says the item is missing (exit 44). Added without `-U`. A missing key with any sealed file in the data folder stops the save. An older app's key is copied only if it opens the tracker | `write_command_never_replaces_an_item`, `a_missing_key_never_gets_a_new_one_over_sealed_files` |
| T15 | Two saves lose a change | One writer through a lock file; a lock from a dead process is broken under a second lock | `saves_at_the_same_time_keep_every_change`, `a_save_removes_only_its_own_lock`, `a_lock_left_by_a_gone_writer_is_broken`, `a_live_writers_lock_is_waited_for` |
| T16 | A move from an older app damages data | `adopt` needs a terminal and Touch ID, copies, compares every byte, refuses links and an existing target, never deletes the source | `an_agent_cannot_copy_the_sealed_files`, `the_copy_is_exact_keeps_the_source_and_refuses_an_existing_target`, `the_copy_refuses_links_and_leaves_nothing_behind` |

## Crypto

- Cipher: AES-256-GCM (RustCrypto `aes-gcm`), a fresh random 12-byte nonce per write.
- Format: `SQV1`, nonce (12), tag (16), ciphertext.
- Additional data: `sidequest-vault:v1:<purpose>`. The old name stays so old files open
  (`opens_a_sidequest_blob`).
- Key: 32 random bytes in the login Keychain, service `paperbeaver`, account `paperwork-key`.
  If it is missing, it is copied once from the `loonleaf` (this app's first name), `cashcast` or `sidequest` item, which stays.
- Adapter: `engine/src/paperwork/vault.rs`.

## Tests never use the real Keychain

When the data folder, and what its `paperwork` points to, is inside `/private/tmp`, `/private/var/folders`
or `/tmp` (fixed paths: `TMPDIR` is not used), the vault never calls `/usr/bin/security`
unless a fake `security` is first on PATH. Tests pass a synthetic key in `PAPERBEAVER_TEST_VAULT_KEY`; only that key skips Touch ID, and it cannot open real data. The vault refuses
that variable for any other folder, and the doctor fails on it.

## Not protected

- Malware, or anyone with a shell as your macOS user. They can read the key with `security`.
  A coding agent with full shell access could too. Skills forbid it: a rule, not a lock.
- An agent that reads your own terminal screen.
- **The guided application.** Any program of yours can run it. `citizenship show` hides ID number
  fields, not names, dates or addresses. A number typed into one of those text fields (a name, an
  address, a job) is shown.
- **Slow guessing.** `screen` says match or mismatch for one value per call, and nothing limits the
  calls. A program that calls it enough times can find an ID number, mostly when it already knows
  part of it. `collect` compares too: it says when your own value differs from a source file.
- The owner check was not tried with a real prompt since `swift` got an empty environment.
- `show --reveal` (a terminal, Touch ID, then the word "reveal") and `citizenship report`
  (Touch ID, no terminal) give out ID numbers. After your yes to `report`, any program of yours
  can read the plain page for 10 minutes, ID numbers included. An agent can start `report`: say no
  to a prompt you did not expect. Source files and screenshots you share with an agent are in its
  transcript.
- The paths given to `attach` and `export-file` show in `ps` and shell history. Keep private words
  out of file names.
- Daily yes, no or not certain answers from the redacted view could, over time, reveal the day a rule flips.
- Someone who can write the folder can put back an older sealed file. GCM proves it is ours, not
  that it is the newest.
- Plain files outside paperbeaver: originals, mail, the official portal. Memory and swap (FileVault
  covers disk).
- Losing the Keychain key: the sealed data is then gone.

## Owner-only steps

1. Sign in to the official IRCC account.
2. Type ID numbers into the official form.
3. Pay the fee.
4. Sign and date the application.
5. Submit it.
6. Take the test and attend the ceremony.
