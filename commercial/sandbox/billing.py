"""Owner-only offline billing simulation. Never issues a production credential."""
import json
import sqlite3
from pathlib import Path

CATALOG = Path(__file__).resolve().parents[1] / "plans.json"


def quote(plan, interval, tax_cents):
    prices = json.loads(CATALOG.read_text(encoding="utf-8"))
    if interval not in ("monthly", "annual") or type(tax_cents) is not int or tax_cents < 0:
        raise ValueError("invalid quote parameters")
    item = next((row for row in prices["plans"] if row["name"] == plan), None)
    if not item or plan in ("Free", "Enterprise"):
        raise ValueError("no checkout for this plan")
    subtotal = item[interval + "Cents"]
    return dict(mode="sandbox", plan=plan, interval=interval, currency=prices["currency"],
                subtotal=subtotal, tax=tax_cents, total=subtotal + tax_cents)


class Sandbox:
    def __init__(self):
        self.db = sqlite3.connect(":memory:")
        self.db.executescript("""
            CREATE TABLE orders(id INTEGER PRIMARY KEY, total INTEGER, state TEXT);
            CREATE TABLE events(id TEXT PRIMARY KEY, order_id INTEGER, outcome TEXT);
        """)

    def order(self, plan, interval, tax_cents, accepted):
        if accepted is not True:
            raise ValueError("terms required")
        total = quote(plan, interval, tax_cents)["total"]
        with self.db:
            return self.db.execute("INSERT INTO orders(total,state) VALUES (?, 'pending')",
                                   (total,)).lastrowid

    def simulate(self, order_id, event_id, outcome, amount, currency):
        """Local test driver only. Has no network listener or signing key."""
        if not event_id or currency != "EUR" or outcome not in ("paid", "failed", "cancelled"):
            raise ValueError("unknown event")
        with self.db:
            order = self.db.execute("SELECT total,state FROM orders WHERE id=?", (order_id,)).fetchone()
            if not order or order[0] != amount:
                raise ValueError("order mismatch")
            prior = self.db.execute("SELECT order_id,outcome FROM events WHERE id=?", (event_id,)).fetchone()
            if prior == (order_id, outcome):
                return order[1]
            if prior or order[1] != "pending":
                raise ValueError("conflicting event")
            self.db.execute("INSERT INTO events VALUES (?,?,?)", (event_id, order_id, outcome))
            self.db.execute("UPDATE orders SET state=? WHERE id=?", (outcome, order_id))
            return outcome

