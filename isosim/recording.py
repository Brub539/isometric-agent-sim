"""Reading the record of a run. engine/src/recording.rs writes it and explains every column."""
import json
from pathlib import Path

import numpy as np

MAGIC = b"ISOSIM01"


class Record:
    """Tables of a run by name: ``record.lives["born"]`` is a column with one entry per life.

    Everything about the run itself, such as its seed and settings, is in ``record.about``.
    """

    def __init__(self, data):
        if data[:8] != MAGIC:
            raise ValueError("this is not a recording of a run")
        size = int.from_bytes(data[8:12], "little")
        self.about = json.loads(data[12:12 + size])
        self.data = data
        for name, table in self.about.pop("tables").items():
            columns = {}
            for field, (kind, start, n) in table["columns"].items():
                column = np.frombuffer(data, "<" + kind, n, 12 + size + start)
                rows = table["rows"]
                columns[field] = column.reshape(rows, -1) if n > rows > 0 else column
            setattr(self, name, columns)

    @classmethod
    def load(cls, path):
        return cls(Path(path).read_bytes())

    def save(self, path):
        Path(path).write_bytes(self.data)
