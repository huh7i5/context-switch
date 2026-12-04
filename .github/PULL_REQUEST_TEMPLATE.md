## Summary

Describe what this pull request changes and why.

## Verification

- [ ] `python -m compileall -q context_switch tests`
- [ ] `python -m unittest discover -s tests -t . -v`
- [ ] Verified changes locally in `--demo` or live session mode

## Checklist

- [ ] Keeps runtime free of external dependencies (`dependencies = []` in `pyproject.toml`)
- [ ] Preserves 100% local `127.0.0.1` binding and read-only transcript scanning
- [ ] Contains zero emojis across UI files and documentation
- [ ] Updated `README.md` and `README_ZH.md` if user-facing behavior changed
