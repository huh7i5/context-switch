@echo off
cd /d "%~dp0"
python -m context_switch --open %*
