// The Plan screen's **Sort rule** list: the rules that are on, and first the name the plan is saved
// under when no rule has it (`Custom - Batch 3`, or an amended batch's own).
export function ruleChoices(view: { sort_rule: string; rules: string[] }): string[] {
  return view.rules.includes(view.sort_rule) ? view.rules : [view.sort_rule, ...view.rules];
}
