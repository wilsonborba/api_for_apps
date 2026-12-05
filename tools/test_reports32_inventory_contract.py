import json
import pathlib
import unittest


ROOT = pathlib.Path(__file__).resolve().parents[1]
REPORTS_SOURCE_HASH = "aa0b8bbf1288601cf1957344ec2385db49af78498a60351e0be7ab575c50341b"


class Reports32InventoryContractTests(unittest.TestCase):
    def test_released_reports_source_pin_and_catalog_inventory(self):
        document = json.loads(
            (ROOT / "src/presentation/assets/openapi.json").read_text()
        )
        self.assertEqual(document["info"]["version"], "1.4.5")

        reports_operations = [
            operation
            for path, methods in document["paths"].items()
            for operation in methods.values()
            if operation.get("tags") == ["reports"]
        ]
        self.assertEqual(len(reports_operations), 92)
        self.assertEqual(
            {operation.get("x-source-tree-sha256") for operation in reports_operations},
            {REPORTS_SOURCE_HASH},
        )
        self.assertIn("/apps/reports/v1/templates", document["paths"])
        self.assertEqual(
            sum(len(methods) for methods in document["paths"].values()), 449
        )
        self.assertEqual(len(document["x-discovery-gaps"]), 3)


if __name__ == "__main__":
    unittest.main()
