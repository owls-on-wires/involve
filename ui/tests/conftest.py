"""Puts the worktree's involve package and ui/ (the `server` package) on the
path, as ui/serve.py does."""

import os
import sys

UI = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path[:0] = [os.path.dirname(UI), UI]
