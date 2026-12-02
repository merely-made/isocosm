import runpy
import unittest
from pathlib import Path


INDEXER = runpy.run_path(str(Path(__file__).resolve().parents[1] / "index_ars_corpus.py"))


class SpellParametersTest(unittest.TestCase):
    def parameters(self, source, definitive=False):
        return INDEXER["sections"](source.encode("utf-8"), definitive)[-1].get("parameters")

    def test_compact_fields_retain_formatting_and_source_lines(self):
        self.assertEqual(
            self.parameters("##### Spell\r\n\r\n**ReAn 15**<br>\r\nR: Touch, D: Conc, T: Group<br>\r\n"),
            {
                "arts_and_level": [[3, "**ReAn 15**<br>"]],
                "range_duration_target": [4, "R: Touch, D: Conc, T: Group<br>"],
            },
        )

    def test_definitive_core_reads_the_immediate_parent_headings(self):
        source = (
            "### Muto Corpus Spells\n#### LEVEL 5\n"
            "##### Spell\nR: Touch, D: Sun, T: Ind<br>\n"
        )
        self.assertIsNone(self.parameters(source))
        self.assertEqual(
            self.parameters(source, definitive=True),
            {
                "arts_and_level": [[1, "### Muto Corpus Spells"], [2, "#### LEVEL 5"]],
                "range_duration_target": [4, "R: Touch, D: Sun, T: Ind<br>"],
            },
        )

    def test_header_only_index_discards_even_complete_parameter_blocks(self):
        source = b"##### Spell\nReAn 15<br>\nR: Touch, D: Conc, T: Group<br>\n"
        rows = INDEXER["sections"](source, include_parameters=False)
        self.assertEqual([row["title"] for row in rows], ["Spell"])
        self.assertNotIn("parameters", rows[0])

    def test_ambiguity_qualifiers_and_missing_fields_leave_heading_only(self):
        for body in (
            "ReAn 15<br>\nR: Touch, D: Conc, T: Group<br>\nR: Voice, D: Conc, T: Group<br>\n",
            "ReAn 15, 3 uses/day\nR: Touch, D: Conc, T: Group<br>\n",
            "ReAn 15<br>\nR: Touch, D: Conc,<br>\n",
            "ReAn 15<br>\nR: Touch, D: Conc, T: Group (3 members)<br>\n",
            "Level 15<br>\nR: Cousin, D: Hour, T: Group<br>\n",
        ):
            with self.subTest(body=body):
                self.assertIsNone(self.parameters(f"##### Heading\n{body}"))


if __name__ == "__main__":
    unittest.main()
