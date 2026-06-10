@echo off
echo 1. Workshop by id
echo 2. Open url in steam
set /p mode=Select mode:
if %mode%==1 goto main
if %mode%==2 goto url
:main
cls
set /p id=Enter workshop item id from link (Example: 3467018190):
start steam://url/CommunityFilePage/%id%
goto main
:url
cls
set /p uri=Enter URL:
start steam://openurl/%uri%
goto url