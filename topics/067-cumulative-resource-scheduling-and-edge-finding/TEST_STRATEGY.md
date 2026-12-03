# Test strategy

| Invariant | Evidence and failure discriminated |
|---|---|
| Keep every start that appears in a feasible assignment | Exhaustive start/presence assignments and a direct per-tick load sum for each of 4,096 deterministic small inputs. A false contradiction or a dropped supported start fails. |
| Dense and boundary-event timetables agree | Compare complete ranges on each small input. The focused touching-event case checks half-open boundaries, own compulsory load, and valid starts on either side of a hole. |
| Window filtering adds sound exclusions | Compare its ranges with timetable output and exact supports. The four-task witness detects lost crossing compulsory area. Lower capacity checks unconditional overload. |
| Optional placement depends on presence | One optional task loses all starts under the window check. A second focused case checks absent tasks and an optional task with demand above capacity. |
| A necessary area test can miss infeasibility | Three pairwise incompatible tasks require six ticks in five. Enumeration rejects that instance while both profile and window checks retain it. |
