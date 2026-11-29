import unittest
from billing import Sandbox, quote


class BillingTest(unittest.TestCase):
    def test_quote_and_consent(self):
        self.assertEqual(quote("Advanced", "annual", 500)["total"], 5499)
        with self.assertRaises(ValueError):
            Sandbox().order("Advanced", "annual", 0, False)
        for plan in ("Free", "Enterprise", "unknown"):
            with self.assertRaises(ValueError):
                quote(plan, "monthly", 0)

    def test_events_and_renewal(self):
        s = Sandbox()
        for i, outcome in enumerate(("paid", "failed", "cancelled", "paid")):
            order = s.order("Standard", "monthly", 0, True)
            for _ in range(2):
                self.assertEqual(s.simulate(order, str(i), outcome, 399, "EUR"), outcome)
            with self.assertRaises(ValueError):
                s.simulate(order, "new", "paid", 399, "EUR")
        with self.assertRaises(ValueError):
            s.simulate(order, "other", "paid", 0, "EUR")

