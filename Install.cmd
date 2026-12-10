@echo off
rem Installs Vicky Love. Drag your runner's folder (or its exe) onto this script, or run it and paste the path.
rem It finds the right way in, in this order:
rem   1. VISE installed there (vise_core.dll): copies mod\vicky-love.asi into its plugins folder (any runner VISE supports);
rem   2. a larp runner (larp.exe: LarpCity, CNF, GIMZZY/Causeway, larp-amd...): copies mod\winmm.dll next to larp.exe;
rem   3. Darner (darner.exe): copies mod\vicky-love.asi as vicky-love.dll into %LOCALAPPDATA%\darner\mods.
rem Nothing else is changed. To remove the mod, read "Removing the mod" in README.md first.
setlocal
set "MOD=%~dp0mod"
if not exist "%MOD%\winmm.dll" goto nofile
if not exist "%MOD%\vicky-love.asi" goto nofile

set "WHERE=%~1"
if not defined WHERE goto ask
goto find

:ask
echo.
echo Where is your runner? Paste the path of its folder (the one with its exe, or its bin folder)
echo and press Enter. You can also drag the folder onto this script instead.
echo.
set /p "WHERE=runner folder: "
if not defined WHERE goto nowhere

:find
set "WHERE=%WHERE:"=%"
if /i "%WHERE:~-4%"==".exe" for %%F in ("%WHERE%") do set "WHERE=%%~dpF"
if "%WHERE:~-1%"=="\" set "WHERE=%WHERE:~0,-1%"

rem 1. VISE, beside the runner's exe (CNF and GIMZZY have it in bin\).
for %%D in ("%WHERE%" "%WHERE%\bin") do if exist "%%~D\vise_core.dll" (
    if not exist "%%~D\plugins" mkdir "%%~D\plugins"
    copy /y "%MOD%\vicky-love.asi" "%%~D\plugins\vicky-love.asi" >nul || goto nocopy
    set "DONE=%%~D\plugins\vicky-love.asi"
    set "HOW=as a VISE plugin"
    goto done
)
rem 2. A larp runner.
for %%D in ("%WHERE%" "%WHERE%\bin") do if exist "%%~D\larp.exe" (
    copy /y "%MOD%\winmm.dll" "%%~D\winmm.dll" >nul || goto nocopy
    set "DONE=%%~D\winmm.dll"
    set "HOW=as winmm.dll next to larp.exe"
    goto done
)
rem 3. Darner: its mods folder (DARNER_HOME if set).
for %%D in ("%WHERE%" "%WHERE%\bin") do if exist "%%~D\darner.exe" (
    set "MODS=%LOCALAPPDATA%\darner\mods"
    if defined DARNER_HOME set "MODS=%DARNER_HOME%\mods"
    goto darner
)
goto nowhere

:darner
if not exist "%MODS%" mkdir "%MODS%"
copy /y "%MOD%\vicky-love.asi" "%MODS%\vicky-love.dll" >nul || goto nocopy
set "DONE=%MODS%\vicky-love.dll"
set "HOW=in Darner's mods folder"
goto done

:done
echo.
echo Installed %HOW%:
echo   %DONE%
echo.
echo Start the game as usual: Lucia is Vicky. The log, protagonist-swap.log, is next to that file.
echo.
pause
exit /b 0

:nofile
echo.
echo The mod files are not next to this script (mod\winmm.dll and mod\vicky-love.asi).
echo Download or unzip the whole repository first, then run this again from that folder.
echo.
pause
exit /b 1

:nowhere
echo.
if defined WHERE echo No runner this script knows was found there:
if defined WHERE echo   %WHERE%
if not defined WHERE echo No folder was given.
echo It looks for VISE (vise_core.dll), larp.exe or darner.exe, in that folder or its bin folder.
echo Other runners: install VISE (github.com/letilav0/VISE) into the runner first, then run this again.
echo.
pause
exit /b 1

:nocopy
echo.
echo Could not copy the mod there. If the game is running, close it and run this again.
echo.
pause
exit /b 1
