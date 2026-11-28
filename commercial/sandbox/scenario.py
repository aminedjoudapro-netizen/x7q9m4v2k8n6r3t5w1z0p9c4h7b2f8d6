"""Interactive owner checkout simulator. Does not access a device or a network."""
import argparse
import json
from billing import Sandbox, quote


def main():
    parser = argparse.ArgumentParser(description="SystemWorks — simulation locale de facturation")
    parser.add_argument("plan")
    parser.add_argument("interval", choices=("monthly", "annual"))
    parser.add_argument("outcome", choices=("paid", "cancelled", "failed"))
    parser.add_argument("--tax-cents", type=int, default=0)
    parser.add_argument("--accept-test-terms", action="store_true")
    args = parser.parse_args()
    try:
        summary = quote(args.plan, args.interval, args.tax_cents)
        print(json.dumps(summary, ensure_ascii=False))
        sandbox = Sandbox()
        order = sandbox.order(args.plan, args.interval, args.tax_cents, args.accept_test_terms)
        result = sandbox.simulate(order, "local-event", args.outcome, summary["total"], summary["currency"])
    except ValueError as error:
        parser.error(str(error))
    print(json.dumps({"mode": "sandbox", "order": order, "result": result, "licenseIssued": False}))


if __name__ == "__main__":
    main()

