/** IRC §7503 federal deadline shifting and deadline IPC response mapping. */

import type { TaxDeadlineResponse } from "./ipc";

export interface FederalDeadlineRow {
  readonly dueDate: string;
  readonly label: string;
  readonly formReference: string;
}

function dcEmancipationDayObserved(year: number): Date {
  const aprilSixteen = new Date(Date.UTC(year, 3, 16));
  const dayOfWeek = aprilSixteen.getUTCDay();
  if (dayOfWeek === 6) {
    return new Date(Date.UTC(year, 3, 15));
  }
  if (dayOfWeek === 0) {
    return new Date(Date.UTC(year, 3, 17));
  }
  return aprilSixteen;
}

function isSameUtcDate(left: Date, right: Date): boolean {
  return (
    left.getUTCFullYear() === right.getUTCFullYear() &&
    left.getUTCMonth() === right.getUTCMonth() &&
    left.getUTCDate() === right.getUTCDate()
  );
}

function shiftIrc7503Deadline(
  year: number,
  monthIndex: number,
  dayOfMonth: number,
): string {
  const candidate = new Date(Date.UTC(year, monthIndex, dayOfMonth));
  for (let dayOffset = 0; dayOffset < 7; dayOffset += 1) {
    const weekday = candidate.getUTCDay();
    const isWeekend = weekday === 0 || weekday === 6;
    const isMlkDay =
      candidate.getUTCMonth() === 0 &&
      weekday === 1 &&
      candidate.getUTCDate() >= 15 &&
      candidate.getUTCDate() <= 21;
    const isEmancipationDay =
      candidate.getUTCMonth() === 3 &&
      isSameUtcDate(
        candidate,
        dcEmancipationDayObserved(candidate.getUTCFullYear()),
      );
    if (!isWeekend && !isMlkDay && !isEmancipationDay) {
      break;
    }
    candidate.setUTCDate(candidate.getUTCDate() + 1);
  }
  return candidate.toISOString().slice(0, 10);
}

export function getFederalDeadlines(
  taxYear: number,
): readonly FederalDeadlineRow[] {
  const followingYear = taxYear + 1;
  return [
    {
      dueDate: shiftIrc7503Deadline(taxYear, 2, 15),
      label: "S-Corp & Partnership Return Due",
      formReference: "Forms 1120-S / 1065",
    },
    {
      dueDate: shiftIrc7503Deadline(taxYear, 3, 15),
      label: "Q1 Estimated Tax Due",
      formReference: "Form 1040-ES",
    },
    {
      dueDate: shiftIrc7503Deadline(taxYear, 5, 15),
      label: "Q2 Estimated Tax Due",
      formReference: "Form 1040-ES",
    },
    {
      dueDate: shiftIrc7503Deadline(taxYear, 8, 15),
      label: "Q3 Estimated & Extended Pass-Through Due",
      formReference: "Form 1040-ES / 1065 / 1120-S",
    },
    {
      dueDate: shiftIrc7503Deadline(followingYear, 0, 15),
      label: "Q4 Estimated Tax Due",
      formReference: "Form 1040-ES",
    },
    {
      dueDate: shiftIrc7503Deadline(followingYear, 0, 31),
      label: "W-2 & 1099-NEC Furnished to Taxpayer",
      formReference: "Forms W-2 / 1099-NEC",
    },
    {
      dueDate: `${String(followingYear)}-02-15`,
      label: "PATH Act EITC / ACTC Refund Hold Ends",
      formReference: "IRC §6402(m)",
    },
    {
      dueDate: shiftIrc7503Deadline(followingYear, 3, 15),
      label: "Individual Return / Extension Due",
      formReference: "Form 1040 / 4868",
    },
    {
      dueDate: shiftIrc7503Deadline(followingYear, 9, 15),
      label: "Extended Individual Return Due",
      formReference: "Form 1040",
    },
  ];
}

export function mapDeadlineResponses(
  responses: readonly TaxDeadlineResponse[],
): readonly FederalDeadlineRow[] {
  return responses.map((deadline) => ({
    dueDate: deadline.due_date,
    label: deadline.label,
    formReference: deadline.form_ref,
  }));
}
