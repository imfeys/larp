@echo off
rem perf-custom launcher: Ryzen 7 9800X3D, RTX 5080 16 GB, 64 GB RAM, 1440p.
rem   Play-Custom.bat [kbm, xbox or ps] [nodefer]
rem "nodefer" turns only the command-list workers off, to compare the two.
setlocal
set "PAD=%~1"
if not defined PAD set "PAD=kbm"
set "TARGET="
if /i "%PAD%"=="kbm" set "TARGET=3-Play-SeriesX-KBM.bat"
if /i "%PAD%"=="xbox" set "TARGET=4-Play-SeriesX-Gamepad-Xbox.bat"
if /i "%PAD%"=="ps" set "TARGET=5-Play-SeriesX-Gamepad-PS.bat"
if not defined TARGET (
    echo Unknown input "%PAD%": use kbm, xbox or ps.
    exit /b 1
)

rem Render for the monitor, not for 4K. DLSS Quality suits 1440p; for more fps
rem use balanced or performance.
set "LARP_RESOLUTION=1440p"
set "LARP_UPSCALER=dlss"
set "LARP_UPSCALER_SCALE=quality"
rem The cap the title aims for; it keeps its own when this is unset.
set "LARP_FRAME_RATE=120"
set "LARP_REFLEX=boost"

rem Keeps up to 256 pipelines made while the world loads (fewer hitches on entry).
set "LARP_KEEP_WORLD_LOAD=1"

rem Title command lists translated on 6 worker threads (upstream PR 2766).
set "LARP_DEFER_RECORD=worker"
set "LARP_DEFER_WORKERS=6"
if /i "%~2"=="nodefer" set "LARP_DEFER_RECORD=0"

rem The fps panel (F9), for comparing.
set "LARP_PERF_OVERLAY=mini"

call "%~dp0%TARGET%"
exit /b %ERRORLEVEL%
