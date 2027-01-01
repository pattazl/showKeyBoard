# showKeyBoard

[English](./readme.md) | [简体中文](./README_CN.md)

## Function Introduction

1. Key statistics with customizable keyboard, view statistics
2. Key display, real-time display of key status, supports multiple display styles for keys, such as rounded corners, fade out, custom movement directions, etc . , support for multiple screens, similar to Carnac
3. Support Chinese and English switching and light & dark theme switching
4. Support parameters import and export
5. Support remote statistics and settings
6. For privacy and security, showKeyBoard only records statistical information, do not record specific content, and save the content locally
7. Support the statstics of mouse and keyboard of different application programs
8. Supports the analysis of the usage time of each application. The basic principle is as follows: count the list of applications used every minute, and then allocate and summarize the usage time to each application,Note: The application requires mouse or keyboard operation.
9. Display the status of control keys/status keys in real-time, including the status of the Caps Lock, Scroll Lock, Num Lock keys, as well as the Ctrl, Shift, and Alt keys.
10. Show the last N keystrokes (not saved)
11. Support gamepad joystick and button detection.
12. Support the synchronization of multiple device records through third-party tools (FreeFileSync is recommended)
13. Supports historical app usage duration statistics, as well as trend analysis of daily usage duration and app count
14. Supports real-time viewing of key information via the web interface. Method: Settings → Popup UI → Web Key Display, it can support the independent display of keys in OBS (Open Broadcaster Software), and can also turn off the desktop key display to show them only in the web.
15. Supports analyzing the usage rate of each finger based on key mapping (customizable).
16. Refer to Manic Time and add a timeline function
16. Refer to Manic Time to add a timeline function, which allows you to view daily activity status and application time distribution. 
17. Based on the timeline, accurately calculate the allocation of time within a certain period and display it using a sunrise chart
18. Support uploading images to create keyboard heat maps and configuring multiple key editing functions. Support Gaussian blur and radial gradient. Keyboard images can be photographed or generated through websites, such as 
[Keyboard Simulator | Design and test virtual keyboards](https://keyboardsimulator.xyz/)  
19. Provide skill.md related to AI, and upload this skill.md and corresponding images to multimodal AI to automatically generate corresponding JSON files, reducing manual configuration workload

## System Requirements

1. Windows 64-bit system or MacOS : Windows10 , Windows11 or MacOS 12 Monterey（x86_64 /aarch64）及以上 is recommended
2. Have a modern browser (Edge/Chrome/FireFox/Safari, etc.)

## How to use

### NodeJs version
>This version starts with 1.xx, and after 1.61, it is dominated by Rust

1. If you have node10 or above environment, or have installed it once, install

   `ShowKeyBoard_Setup_(version)_(date)(node).exe` or `ShowKeyBoard_Setup_(version)_(date).node.exe`

2. Some companies may have installed encryption software, which will encrypt the configuration files, causing all parameters to become invalid. In this case, you can rename `./httpdist/dist/node.exe` in the installation directory to `./httpdist/dist/chrome.exe`, and modify the `showKeyBoard.ini` file in the installation directory by adding the parameter `serverExecName=./httpdist/dist/chrome.exe`.

### Rust version

>This version starts with 2.xx

All user data has been migrated to the following locations: For Windows, the user directory is %USERPROFILE%\Documents\ [Documents]; for MacOS, it is ~/Documents [Documents]

```powershell
User directory\ShowKeyBoard\
├─ records.db ← Main statistical database
├─ showKeyBoard.ini ← Main configuration file
├─ KeyList.txt ← Key display and matching list
├─ kbserver.pid ← Process ID, used for data retention in case of abnormal power loss
├─ lastRecord.json ← Last temporary data, used for data retention in case of abnormal power loss
├─ updateTime.txt ← Last updated time, used for data retention in case of abnormal power loss
├─ dbs\ ← Shared/Other Device Libraries
├─ backup\ ← Local data backup repository; automatic backup upon restart, scheduled cleanup
├─ share\ ← Backup repository of other terminals, which will be automatically converted to dbs for access
└── uploads\ ← directory for user uploads
```



#### Windows system

Install for the first time, install

`ShowKeyBoard_Setup_(version)_(date).exe`

Unzip version as below,  please note that manual backup and restore of data is required when update

`ShowKeyBoard_portable_(version)_(date).7z`

Follow the prompts to select during installation, such as whether to keep the configuration, whether to create a shortcut, etc. The default configuration can be used in general

**Note**:

1. Due to the use of system hooks, some computers may report viruses by mistake and need to be trusted.
2. On some systems, you may need to run in administrator mode, otherwise showKeyBoard will not be able to listen to the keys

Launch showkeyboard.exe

#### MacOS system

download install file `ShowKeyBoard_macos_(version)_(date).dmg`

1. Direct drag installation
2. Release in system settings
1. The prompt "Finish" pops up
2. Open: System Settings → Privacy and Security, scroll down
3. In the "Security" block, a line will appear: * * ShowKeyBoard has been blocked because it is from an unidentified developer**
4. Click "Still Open" on the right and enter the power on password to confirm
3. Since the program needs to read mouse and keyboard events, it needs to check ShowKeyBoard.app in `System Settings ->Privacy and Security ->Auxiliary Functions or Device Control and Data Access `   
4. If you want to upgrade, you need to first delete ShowKeyBoard.app in `System Settings ->Privacy and Security ->Auxiliary Functions  or Device Control and Data Access `->` Restart the program and then allow

### Synchronization

Here is an example of FreeFileSync synchronization FTP

1. First set the directory where shared files are saved. The default directory is share in the user directory
2. Configure synchronization between local share and FTP server in FreeFileSync, and generate the synchronization file as ffs_batch file, such as Keyboard.ffs_batch
3. Set the **Interval hours for generating shared files** to indicate how often local records are packaged
4. Set the command to be automatically executed after packaging. If FreeFileSync is installed, you can directly execute the ffs_batch file. For example, the command can be configured as Keyboard.ffs_batch above
5. The share name defaults to the computer name, which can be changed by itself and will be displayed in the history and statistics module
6. The system will check the files in the shared file directory every minute and decompress them to the **dbs** directory. If there are updates, they will be decompressed again
7. In the history and statistics module, you can select and view the records of other devices after local decompression

分享

## Screenshot

![realtime show keystroke status and content](screenshot/%E5%AE%9E%E6%97%B6%E6%98%BE%E7%A4%BA%E6%8C%89%E9%94%AE%E7%8A%B6%E6%80%81%E5%92%8C%E5%86%85%E5%AE%B9.gif)

![history keystroke trend](screenshot/%E5%8E%86%E5%8F%B2%E6%8C%89%E9%94%AE%E8%B6%8B%E5%8A%BF.png)

![realtime keystroke heatmap](screenshot/%E5%AE%9E%E6%97%B6%E6%8C%89%E9%94%AE%E7%83%AD%E5%8A%9B%E5%9B%BE.jpg)

![finger usage](screenshot/finger.png)

![today-usage-app](screenshot/today.png)

![custom keyboard](screenshot/%E8%87%AA%E5%AE%9A%E4%B9%89%E9%94%AE%E7%9B%98.png)

![setting](screenshot/setting.png)

![data](screenshot/data.png)

![keymap](screenshot/keymap.png)

![dialogsetting](screenshot/dialogsetting.png)

![appStat](screenshot/appStat.png)

![appHistory](screenshot/appHistory.png)

Daily timeline statistics


![image-2](screenshot/timeline.png)  


Analysis of total time over a period of time

![image](screenshot/sun.png)

Custom Image Keyboard Editing Interface

![keyboardImage](screenshot/keyboardImageset.png)

Custom Image Keyboard Display Interface

![keyboardImageShow](screenshot/keyboardImageShow.png)

## Technical Architecture

The key monitoring client uses AutoHotkey v2.1alpha.18 + Windows API

The interface display uses HTML, and node does WebSocket and HTTP communication

The client program only reads the configuration file and sends data, and does not write the configuration file

The client includes a low-level hook process, which is used to decouple the process and the display of the data processing interface.

The HTTP side writes the configuration file and receives the HTML front-end data

Nodejs Version

```mermaid
graph LR
Client -->|Post/Launch|NodeServer ---|WebSocket/Post/Get|Web
NodeServer -->|WebSocket|Client
NodeServer ---|R/W|ConfigFile
ConfigFile -->|Reload|Client
HookKey -->|SendMessage|Client
Client -->|Launch|HookKey
```

Rust Version


```mermaid
graph LR
Client -->|Post/Launch|Server ---|WebSocket/Post/Get|Web
Server ---|WebSocket|Client
Server ---|R/W|ConfigFile
ConfigFile ---|R/W|Client
```

## Compile Instructions

1. `http` is the server-side code, use `npm run build` to package and generate the `httpdist` directory
2. `ui-helper` is the client configuration page `npm run build` to generate the `dist` directory, which needs to be placed in the `httpdist/dist/ui` directory when publishing
3. The root directory is the AutoHotkey  v2.1alpha.18 script, which needs to be packaged into exe with the AutoHotkey tool for `showKeyBoard.ahk`, and the corresponding exe file needs to be placed in the same level directory as `httpdist`
4.  Starting from version 2.0, Autohotkey and nodejs have been replaced with rust+slint implementation

## Directory Description

1. `KeyList.txt` in the root directory saves key characters directory. `showKeyBoard.ini` saves the client configuration , move to user directory 
2. `httpdist/dist/records.db` saves the statistical information of the keys and the related configuration information of the statistics, move to user directory 
3. `showkeyboard.exe` provides both front-end key display and back-end `http/websocket` services

## Secondary Development

Each directory contains a `readme.md` or `readme.txt` with relevant instructions. For development interfaces, see [Interface Description](./interface.md).

## Known Issues

When input is entered rapidly, there may be a slight delay in the interface display as the input is processed through a queue.


## Thanks

The client function refers to part of the design of [KMCounter](https://github.com/telppa/KMCounter) and [Carnac](https://github.com/Code52/carnac)

The UI interface uses the [Naive UI](https://www.naiveui.com/) framework