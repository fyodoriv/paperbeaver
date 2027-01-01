// Loaded by the guide check stories: "today" is PIN_DAY (tests/e2e/lib.sh), not the calendar day.
// Only a Date with no argument changes. Date.now() stays real, so time limits still work.
const Real = Date;
const day = `${process.env.PIN_DAY}T12:00:00Z`;
globalThis.Date = class extends Real {
  constructor(...args) {
    super(...(args.length ? args : [day]));
  }
};
