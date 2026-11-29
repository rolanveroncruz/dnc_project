# When Can an Approval Code Be Released?

An approval code is our "yes" for a dental service. Before the system gives one out, it checks a few rules. If any rule fails, the system shows a message explaining why, and no code is given.

## The 6 rules

**Rule 1: One code per request.**
Each verification can only have one approval code. If a code was already given, the system shows you that same code again. It will not make a second one.

**Rule 2: The member must still have the service available.**
Each member's plan allows a certain number of times they can get each service. For example, a plan might allow 2 fillings. If the member already used them all, we cannot approve another one. If the plan doesn't list a service at all, it counts as 0 allowed. A few services are unlimited, and the limit never applies to those.

**Rule 3: No more than 3 approvals per dentist, patient and day.**
One dentist can get at most 3 approval codes for the same patient on the same service date. A 4th is denied.

**Rule 4: Two different dentists can't be approved for the same work on the same tooth on the same day.**
If Dentist A already got a code for a service on a patient's tooth for a certain day, Dentist B cannot get a code for that same service on that same tooth that same day. If surfaces were chosen, it counts as the same work when they share at least one surface.

**Rule 5: The same dentist can't be approved twice for the same work on the same tooth on the same day.**
If a dentist already got a code for a service on a tooth for a certain day, they can't get another one for the same service, tooth, surfaces and Comments choice that day. If they choose a different Comments option, such as "First Time" and then "Root Fragment", it can be approved.

**Rule 6: No work on a tooth that has already been pulled.**
Once a tooth has been extracted (we gave a code for the extraction), we can't approve any later service on that tooth, even from a different dentist.
- The service date is what matters, not the day you are entering it. Dentists sometimes report late, so a service dated **before** the extraction can still be approved.
- A service on the **same day** as the extraction is allowed.
- Only that tooth is affected, not the patient's other teeth.

## Exceptions

Some services are allowed to skip some of the rules. The system does this automatically based on the service and the choice you make in the **Comments** drop-down.

| Service | Comments choice | Rules skipped |
|---|---|---|
| **Tooth Extraction** | **Root Fragment** | Rules 4, 5 and 6 |
| **Permanent Fillings** (per tooth or per surface) | **Backjob** | Rules 4 and 5 |
| **Temporary Fillings** | Any choice | Rules 4 and 5 |
| **Recementation of Jacket Crown** | Any choice | Rules 4 and 5 |

**What this means in practice:**
- A **Root Fragment** extraction is allowed even if the tooth was already extracted, because a leftover piece of root may still need to be removed. It also skips the same-day duplicate checks.
- A **Backjob** is a redo of a filling that didn't hold up. It can be approved even if a filling was already approved for that tooth.
- **Temporary fillings** and **recementation of crowns** can be repeated, so duplicates on the same day are fine.

**The exceptions only skip Rules 4, 5 and 6.** Rules 1, 2 and 3 **always apply**. Even a Backjob or a temporary filling is denied if the member has used up their plan limit (Rule 2), or if the dentist already has 3 approvals that day for the patient (Rule 3).

The exception depends on the Comments choice for **Tooth Extraction** and **Permanent Fillings**. If you pick "First Time" instead of "Root Fragment" or "Backjob", the normal rules apply.

## Denial messages

| Message | What it means |
|---|---|
| Approval code already released for this verification | Rule 1 |
| Endorsement service limit exceeded for this member | Rule 2 |
| Approval code release limit exceeded for this dentist, member, and service date | Rule 3 |
| Same dental service on same day already has an approved verification on this tooth and surface by another dentist | Rule 4 |
| Same dental service already has an approved verification on this tooth, surface, and service type for this dentist | Rule 5 |
| This tooth was already extracted on an earlier date, so no further service can be released for it | Rule 6 |

## Tips

- If a request is denied, check that the **service date**, **tooth** and **surfaces** you entered are correct. A typo in the tooth number or date can cause a denial.
- The rules are checked in order, so the message you see is for the **first** rule that failed. Fixing that issue may bring up a different message from a later rule.
- If you think a denial is wrong, don't try to work around it. Ask your supervisor.

The system only decides based on codes already released. It doesn't know about work that has not been approved yet.
