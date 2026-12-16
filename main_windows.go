package main

import (
	_ "embed"
	"encoding/json"
	"os"
	"path/filepath"
	"runtime"
	"time"
	"unsafe"

	web "github.com/jchv/go-webview2"
	"golang.org/x/sys/windows"
)

//go:embed index.html
var html string

var user = windows.NewLazySystemDLL("user32.dll")

func call(name string, args ...uintptr) uintptr {
	r, _, _ := user.NewProc(name).Call(args...)
	return r
}
func ptr(s string) uintptr { return uintptr(unsafe.Pointer(windows.StringToUTF16Ptr(s))) }
func fail(message string) {
	call("MessageBoxW", 0, ptr(message), ptr("MoveTime"), 16)
	os.Exit(1)
}
func main() {
	runtime.LockOSThread()
	lock, err := windows.CreateMutex(nil, false, windows.StringToUTF16Ptr("Local\\MoveTime-Desktop"))
	if err != nil {
		fail("MoveTime уже запущен или недоступен. Проверь панель задач.")
	}
	defer windows.CloseHandle(lock)
	exe, _ := os.Executable()
	path := filepath.Join(filepath.Dir(exe), "MoveTime.json")
	raw, err := os.ReadFile(path)
	if os.IsNotExist(err) {
		raw = []byte("null")
	} else if err != nil || !json.Valid(raw) {
		fail("Не получилось прочитать MoveTime.json. Проверь файл.")
	}
	call("SetProcessDPIAware")
	w := web.NewWithOptions(web.WebViewOptions{AutoFocus: true, WindowOptions: web.WindowOptions{Title: "MoveTime", Width: 930, Height: 730, Center: true}})
	if w == nil {
		fail("Для запуска нужен Microsoft Edge WebView2 Runtime.")
	}
	defer w.Destroy()
	h := uintptr(w.Window())
	w.SetSize(420, 460, web.HintMin)
	w.Bind("loadState", func() string { return string(raw) })
	w.Bind("saveState", func(data string) error {
		if err := os.WriteFile(path+".tmp", []byte(data), 0600); err != nil {
			return err
		}
		if err := os.Rename(path+".tmp", path); err != nil {
			return err
		}
		raw = []byte(data)
		return nil
	})
	var active, mini, zoom bool
	w.Bind("overlay", func(on, big, sound bool) {
		if on == active {
			return
		}
		active = on
		if on {
			mini = call("IsIconic", h) != 0
			zoom = call("IsZoomed", h) != 0
			if mini {
				call("ShowWindow", h, 9)
			}
			if big {
				call("ShowWindow", h, 3)
			}
			call("SetWindowPos", h, ^uintptr(0), 0, 0, 0, 0, 3)
			call("SetForegroundWindow", h)
			if sound {
				call("MessageBeep", 64)
			}
		} else {
			call("SetWindowPos", h, ^uintptr(1), 0, 0, 0, 0, 19)
			if !zoom {
				call("ShowWindow", h, 9)
			}
			if mini {
				call("ShowWindow", h, 6)
			}
		}
	})
	w.SetHtml(html)
	go func() {
		for range time.Tick(time.Second) {
			w.Dispatch(func() { w.Eval("window.tick?.()") })
		}
	}()
	w.Run()
}
