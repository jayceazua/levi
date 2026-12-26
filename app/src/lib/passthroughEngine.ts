import { getYearLaw } from "../data/yearLaws";
import type {
  Form1065Input,
  Form1065Result,
  Form1120SInput,
  Form1120SResult,
  PartnershipPartnerK1,
  SCorpShareholderK1,
} from "../types/passthrough";

function round2(value: number): number {
  return Math.round(value * 100) / 100;
}

function computeFica(earnings: number, ssWageBase: number): number {
  if (earnings <= 0) {
    return 0;
  }
  const ssTax = Math.min(earnings, ssWageBase) * 0.124;
  const medicareTax = earnings * 0.029;
  return round2(ssTax + medicareTax);
}

function evaluateCompGuard(
  officerComp: number,
  ordinaryIncome: number,
  distributions: number,
): { readonly status: "ok" | "warning"; readonly note: string } {
  const preSalary = officerComp + Math.max(0, ordinaryIncome);
  if (distributions > 0 && officerComp <= 0) {
    return {
      status: "warning",
      note: "Rev. Rul. 74-44 warning: Distributions paid with $0.00 W-2 officer salary — IRS may reclassify distributions as wages.",
    };
  }
  if (preSalary > 0 && distributions > 0 && officerComp < preSalary * 0.3) {
    return {
      status: "warning",
      note: `Rev. Rul. 74-44 check: Officer W-2 salary ($${officerComp.toLocaleString("en-US")}) is below 30% of pre-salary profit ($${preSalary.toLocaleString("en-US")}). Document wage comparables.`,
    };
  }
  return {
    status: "ok",
    note: `Officer W-2 salary ($${officerComp.toLocaleString("en-US")}) satisfies baseline Rev. Rul. 74-44 distribution ratio check.`,
  };
}

/** Formats exact currency amounts consistently across entity form sheets. */
export function formatEntityUsd(value: number): string {
  const prefix = value < 0 ? "-$" : "$";
  return `${prefix}${Math.abs(value).toLocaleString("en-US", {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  })}`;
}

/** Local zero-network Form 1120-S, K-1, Form 7203, AAA, and S-Corp savings evaluator. */
export function computeForm1120SLocal(input: Form1120SInput): Form1120SResult {
  const grossProfit = round2(input.gross_receipts - input.cost_of_goods_sold);
  const totalDeductions = round2(
    input.officer_compensation + input.other_deductions,
  );
  const ordinaryIncome = round2(grossProfit - totalDeductions);
  const endingAaa = round2(
    input.beginning_aaa +
      ordinaryIncome -
      input.nondeductible_expenses -
      input.total_distributions,
  );

  const compCheck = evaluateCompGuard(
    input.officer_compensation,
    ordinaryIncome,
    input.total_distributions,
  );
  const alerts: string[] = [];
  if (compCheck.status === "warning") {
    alerts.push(compCheck.note);
  }
  if (endingAaa < 0) {
    alerts.push(
      `Schedule M-2 AAA warning: Ending AAA is negative (${formatEntityUsd(endingAaa)}).`,
    );
  }

  const shareholderK1s: SCorpShareholderK1[] = input.shareholders.map(
    (owner) => {
      const ratio = owner.ownership_pct / 100;
      const box1 = round2(ordinaryIncome * ratio);
      const dist = round2(input.total_distributions * ratio);
      const nonded = round2(input.nondeductible_expenses * ratio);
      const posIncome = Math.max(0, box1);
      const lossAbs = Math.max(0, -box1);
      const basisBeforeDist = round2(
        owner.beginning_stock_basis + owner.stock_contributions + posIncome,
      );
      const excessGain = round2(Math.max(0, dist - basisBeforeDist));
      const afterDist = Math.max(0, basisBeforeDist - dist);
      const afterNonded = Math.max(0, afterDist - nonded);
      const endingBasis = round2(Math.max(0, afterNonded - lossAbs));
      const lossCap = afterNonded + Math.max(0, owner.beginning_debt_basis);
      const suspendedLoss = round2(Math.max(0, lossAbs - lossCap));

      if (excessGain > 0) {
        alerts.push(
          `Form 7203 alert (${owner.name}): Distributions exceed stock basis by ${formatEntityUsd(excessGain)} (IRC §1368(b)(2) capital gain).`,
        );
      }
      if (suspendedLoss > 0) {
        alerts.push(
          `Form 7203 alert (${owner.name}): ${formatEntityUsd(suspendedLoss)} loss suspended by basis limit (IRC §1366(d)).`,
        );
      }

      return {
        name: owner.name,
        ownership_pct: owner.ownership_pct,
        box1_ordinary_income: box1,
        box16d_distributions: dist,
        box17a_qbi_income: posIncome,
        box17b_w2_wages: round2(input.officer_compensation * ratio),
        basis_before_distributions: basisBeforeDist,
        ending_stock_basis: endingBasis,
        excess_distribution_gain: excessGain,
        suspended_loss: suspendedLoss,
      };
    },
  );

  const ssWageBase = getYearLaw(input.tax_year).ssWageBase;
  const preSalaryProfit = round2(input.officer_compensation + ordinaryIncome);
  const schCSeTax = computeFica(
    round2(Math.max(0, preSalaryProfit) * 0.9235),
    ssWageBase,
  );
  const scorpFica = computeFica(
    Math.max(0, input.officer_compensation),
    ssWageBase,
  );
  const savings = round2(schCSeTax - scorpFica);

  return {
    tax_year: input.tax_year,
    entity_name: input.entity_name,
    gross_profit: grossProfit,
    officer_compensation: input.officer_compensation,
    total_deductions: totalDeductions,
    ordinary_business_income: ordinaryIncome,
    ending_aaa: endingAaa,
    reasonable_comp_status: compCheck.status,
    reasonable_comp_note: compCheck.note,
    shareholder_k1s: shareholderK1s,
    scorp_comparison: {
      pre_salary_profit: preSalaryProfit,
      schedule_c_se_tax: schCSeTax,
      scorp_payroll_fica: scorpFica,
      estimated_payroll_tax_savings: savings,
      summary_note:
        savings > 0
          ? `S-Corp saves ~${formatEntityUsd(savings)} in FICA/SE tax vs. Schedule C (factor in payroll cost and QBI base).`
          : "At this profit/salary mix, Schedule C SE tax is equal to or lower than S-Corp W-2 payroll FICA.",
    },
    alerts,
  };
}

/** Local zero-network Form 1065, partner K-1, SE earnings, and §704(b) capital evaluator. */
export function computeForm1065Local(input: Form1065Input): Form1065Result {
  const grossProfit = round2(input.gross_receipts - input.cost_of_goods_sold);
  const totalGuaranteed = round2(
    input.partners.reduce((sum, item) => sum + item.guaranteed_payment, 0),
  );
  const totalDeductions = round2(totalGuaranteed + input.other_deductions);
  const ordinaryIncome = round2(grossProfit - totalDeductions);
  const alerts: string[] = [];

  const partnerK1s: PartnershipPartnerK1[] = input.partners.map((partner) => {
    const ratio = partner.profit_pct / 100;
    const box1 = round2(ordinaryIncome * ratio);
    const box4c = round2(partner.guaranteed_payment);
    const box14a = partner.is_general_partner ? round2(box1 + box4c) : box4c;
    const endingCapital = round2(
      partner.beginning_capital +
        partner.capital_contributed +
        box1 -
        partner.distributions,
    );
    if (endingCapital < 0) {
      alerts.push(
        `Form 1065 Item L alert (${partner.name}): Ending capital is negative (${formatEntityUsd(endingCapital)}); verify IRC §752 debt allocation.`,
      );
    }
    return {
      name: partner.name,
      profit_pct: partner.profit_pct,
      box1_ordinary_income: box1,
      box4c_guaranteed_payments: box4c,
      box14a_self_employment_earnings: box14a,
      box19a_distributions: round2(partner.distributions),
      box20z_qbi_income: Math.max(0, box1),
      ending_capital: endingCapital,
    };
  });

  return {
    tax_year: input.tax_year,
    entity_name: input.entity_name,
    gross_profit: grossProfit,
    total_guaranteed_payments: totalGuaranteed,
    total_deductions: totalDeductions,
    ordinary_business_income: ordinaryIncome,
    partner_k1s: partnerK1s,
    alerts,
  };
}
