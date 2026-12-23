// CheckState desktop companion for Linux and macOS.
package main

import (
	"context"
	"crypto/rand"
	_ "embed"
	"encoding/json"
	"fmt"
	"net"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"strconv"
	"strings"
	"sync/atomic"
	"time"
)

func tr(lang, uk, ru, en string) string {
	switch lang {
	case "ru":
		return ru
	case "en":
		return en
	default:
		return uk
	}
}

func normLang(s string) string {
	switch strings.ToLower(strings.TrimSpace(s)) {
	case "en":
		return "en"
	case "ru":
		return "ru"
	default:
		return "uk"
	}
}

//go:embed index.html
var page []byte

type Card struct {
	Title   string
	Lines   []string
	Warning bool
}
type Report struct {
	Device, Platform, Profile string
	Cards                     []Card
	Smartctl                  bool
}

func (c *Card) add(key, value string) {
	if value != "" {
		c.Lines = append(c.Lines, key+" · "+value)
	}
}
func read(path string) string { b, _ := os.ReadFile(path); return strings.TrimSpace(string(b)) }
func command(name string, args ...string) string {
	ctx, cancel := context.WithTimeout(context.Background(), 8*time.Second)
	defer cancel()
	cmd := exec.CommandContext(ctx, name, args...)
	cmd.Env = append(os.Environ(), "LC_ALL=C", "LANG=C")
	out, _ := cmd.Output()
	return strings.TrimSpace(string(out))
}
func field(text, key string) string {
	for _, line := range strings.Split(text, "\n") {
		k, v, ok := strings.Cut(line, ":")
		if ok && strings.TrimSpace(k) == key {
			return strings.TrimSpace(v)
		}
	}
	return ""
}
func number(s string) float64 { v, _ := strconv.ParseFloat(strings.TrimSpace(s), 64); return v }
func gib(bytes float64, lang string) string {
	if bytes <= 0 {
		return ""
	}
	return fmt.Sprintf("%.1f %s", bytes/(1<<30), tr(lang, "ГіБ", "ГиБ", "GiB"))
}
func (c *Card) capacity(full, design float64, lang string) {
	if full > 0 && design > 0 {
		wear := max(0, 100*(1-full/design))
		c.add(tr(lang, "Знос", "Износ", "Wear"), fmt.Sprintf("%.1f%%", wear))
		c.Warning = c.Warning || wear >= 20
	}
}
func (c *Card) smart(path, lang string) {
	var data struct {
		Status struct{ Passed *bool } `json:"smart_status"`
		Temp   struct{ Current *int } `json:"temperature"`
		Hours  struct{ Hours *int }   `json:"power_on_time"`
		NVMe   struct {
			Used   *int `json:"percentage_used"`
			Errors *int `json:"media_errors"`
		} `json:"nvme_smart_health_information_log"`
		ATA struct {
			Table []struct {
				ID  int
				Raw struct{ Value int }
			}
		} `json:"ata_smart_attributes"`
		Model string `json:"model_name"`
	}
	raw := command("smartctl", "-a", "-j", path)
	if json.Unmarshal([]byte(raw), &data) != nil || data.Status.Passed == nil {
		c.add("SMART", tr(lang, "немає доступу або підтримки", "нет доступа или поддержки", "unavailable or unsupported"))
		return
	}
	if *data.Status.Passed {
		c.add("SMART", "OK")
	} else {
		c.add("SMART", tr(lang, "ризик відмови", "риск отказа", "failure risk"))
		c.Warning = true
	}
	if data.Temp.Current != nil {
		c.add(tr(lang, "Температура", "Температура", "Temperature"), fmt.Sprintf("%d °C", *data.Temp.Current))
		c.Warning = c.Warning || *data.Temp.Current >= 70
	}
	if data.Hours.Hours != nil {
		c.add(tr(lang, "Напрацювання", "Наработка", "Power-on hours"), fmt.Sprintf("%d %s", *data.Hours.Hours, tr(lang, "год", "ч", "h")))
	}
	if data.NVMe.Used != nil {
		c.add(tr(lang, "Знос", "Износ", "Wear"), fmt.Sprintf("%d%%", *data.NVMe.Used))
		c.Warning = c.Warning || *data.NVMe.Used > 30
	}
	if data.NVMe.Errors != nil {
		c.add(tr(lang, "Помилки носія", "Ошибки носителя", "Media errors"), strconv.Itoa(*data.NVMe.Errors))
		c.Warning = c.Warning || *data.NVMe.Errors > 0
	}
	for _, a := range data.ATA.Table {
		if strings.Contains(strings.ToUpper(data.Model), "HYNIX SC311") && a.ID == 233 && a.Raw.Value&255 <= 100 {
			wear := 100 - (a.Raw.Value & 255)
			c.add(tr(lang, "Знос", "Износ", "Wear"), fmt.Sprintf("%d%%", wear))
			c.Warning = c.Warning || wear > 30
		}
	}
}
func linux(r *Report, lang string) {
	dmi := "/sys/class/dmi/id/"
	vendor, model := read(dmi+"sys_vendor"), read(dmi+"product_name")
	r.Device = strings.TrimSpace(vendor + " " + model)
	if r.Device == "" {
		r.Device = strings.Trim(read("/proc/device-tree/model"), "\x00")
	}
	if strings.HasPrefix(strings.ToLower(vendor), "dell") && strings.Contains(strings.ToLower(model), "latitude 7320 detachable") {
		r.Profile = "Dell Latitude 7320 Detachable"
	}
	for _, s := range strings.Split(read("/etc/os-release"), "\n") {
		if strings.HasPrefix(s, "PRETTY_NAME=") {
			r.Platform = strings.Trim(s[12:], "\"")
		}
	}
	hw := Card{Title: tr(lang, "Комплектація", "Комплектация", "Hardware")}
	kind := tr(lang, "ПК", "ПК", "PC")
	switch read(dmi + "chassis_type") {
	case "8", "9", "10", "11", "14":
		kind = tr(lang, "Ноутбук", "Ноутбук", "Laptop")
	case "30", "32":
		kind = tr(lang, "Планшет", "Планшет", "Tablet")
	case "31":
		kind = tr(lang, "Трансформер", "Трансформер", "Convertible")
	case "13":
		kind = tr(lang, "Моноблок", "Моноблок", "All-in-One")
	}
	hw.add(tr(lang, "Тип", "Тип", "Type"), kind)
	cpu := field(read("/proc/cpuinfo"), "model name")
	if cpu == "" {
		cpu = field(command("lscpu"), "Model name")
	}
	hw.add(tr(lang, "Процесор", "Процессор", "CPU"), cpu)
	ram := number(strings.TrimSuffix(field(read("/proc/meminfo"), "MemTotal"), "kB")) * 1024
	hw.add(tr(lang, "Доступна системі ОЗП", "Доступная системе ОЗУ", "Available RAM"), gib(ram, lang))
	if r.Profile != "" && ram > 0 && ram < 15*(1<<30) {
		hw.add(tr(lang, "Профіль", "Профиль", "Profile"), tr(lang, "перевірте вимогу 16 ГіБ ОЗП", "проверьте требование 16 ГиБ ОЗУ", "verify 16 GiB RAM requirement"))
		hw.Warning = true
	}
	for _, line := range strings.Split(command("lspci"), "\n") {
		if strings.Contains(line, "VGA") || strings.Contains(line, "3D controller") || strings.Contains(line, "Display controller") {
			hw.add(tr(lang, "Графіка", "Графика", "Graphics"), line)
		}
	}
	hw.add(tr(lang, "Ядро", "Ядро", "Kernel"), command("uname", "-r"))
	r.Cards = append(r.Cards, hw)
	batteries, _ := filepath.Glob("/sys/class/power_supply/*")
	for _, b := range batteries {
		get := func(k string) string { return read(filepath.Join(b, k)) }
		if get("type") != "Battery" || get("scope") == "Device" {
			continue
		}
		c := Card{Title: tr(lang, "Батарея", "Батарея", "Battery") + " · " + filepath.Base(b)}
		c.add(tr(lang, "Стан", "Состояние", "Status"), get("status"))
		c.add(tr(lang, "Цикли", "Циклы", "Cycles"), get("cycle_count"))
		if charge := get("capacity"); charge != "" {
			c.add(tr(lang, "Заряд", "Заряд", "Charge"), charge+"%")
		}
		for _, unit := range []string{"energy", "charge"} {
			full, design := number(get(unit+"_full")), number(get(unit+"_full_design"))
			if full > 0 && design > 0 {
				c.capacity(full, design, lang)
				suffix := tr(lang, "Вт·год", "Вт·ч", "Wh")
				if unit == "charge" {
					suffix = tr(lang, "А·год", "А·ч", "Ah")
				}
				c.add(tr(lang, "Повна / проєктна", "Полная / проектная", "Full / design"), fmt.Sprintf("%.2f / %.2f %s", full/1e6, design/1e6, suffix))
				break
			}
		}
		r.Cards = append(r.Cards, c)
	}
	disks, _ := filepath.Glob("/sys/block/*")
	for _, p := range disks {
		name := filepath.Base(p)
		if strings.HasPrefix(name, "loop") || strings.HasPrefix(name, "ram") || strings.HasPrefix(name, "zram") || strings.HasPrefix(name, "dm-") {
			continue
		}
		size := number(read(p+"/size")) * 512
		if size == 0 {
			continue
		}
		c := Card{Title: tr(lang, "Диск", "Диск", "Drive") + " · " + name}
		c.add(tr(lang, "Модель", "Модель", "Model"), read(p+"/device/model"))
		c.add(tr(lang, "Обсяг", "Объём", "Size"), fmt.Sprintf("%.1f %s", size/1e9, tr(lang, "ГБ", "ГБ", "GB")))
		if r.Smartctl {
			c.smart("/dev/"+name, lang)
		} else {
			c.add("SMART", tr(lang, "потрібна smartctl", "нужна smartctl", "requires smartctl"))
		}
		r.Cards = append(r.Cards, c)
	}
	security := Card{Title: tr(lang, "Система й захист", "Система и защита", "System & security")}
	security.add("TPM", read("/sys/class/tpm/tpm0/tpm_version_major"))
	security.add(tr(lang, "Кореневий том", "Корневой том", "Root volume"), command("findmnt", "-n", "-o", "SOURCE,FSTYPE", "/"))
	security.add("Secure Boot", command("mokutil", "--sb-state"))
	r.Cards = append(r.Cards, security)
}
func mac(r *Report, lang string) {
	r.Platform = "macOS " + command("sw_vers", "-productVersion")
	r.Device = command("sysctl", "-n", "hw.model")
	hw := Card{Title: tr(lang, "Комплектація", "Комплектация", "Hardware")}
	info := command("system_profiler", "SPHardwareDataType", "SPDisplaysDataType")
	hw.add(tr(lang, "Модель", "Модель", "Model"), field(info, "Model Name"))
	hw.add(tr(lang, "Процесор", "Процессор", "CPU"), command("sysctl", "-n", "machdep.cpu.brand_string"))
	hw.add(tr(lang, "Чип", "Чип", "Chip"), field(info, "Chip"))
	hw.add(tr(lang, "ОЗП", "ОЗУ", "RAM"), gib(number(command("sysctl", "-n", "hw.memsize")), lang))
	hw.add(tr(lang, "Графіка", "Графика", "Graphics"), field(info, "Chipset Model"))
	hw.add(tr(lang, "Екран", "Экран", "Display"), field(info, "Resolution"))
	r.Cards = append(r.Cards, hw)
	power := command("system_profiler", "SPPowerDataType")
	raw := command("ioreg", "-rc", "AppleSmartBattery")
	if raw != "" || field(power, "Cycle Count") != "" {
		c := Card{Title: tr(lang, "Батарея", "Батарея", "Battery")}
		c.add(tr(lang, "Стан", "Состояние", "Condition"), field(power, "Condition"))
		c.add(tr(lang, "Цикли", "Циклы", "Cycles"), field(power, "Cycle Count"))
		health := field(power, "Maximum Capacity")
		if strings.HasSuffix(health, "%") {
			c.add(tr(lang, "Залишок ресурсу", "Остаток ресурса", "Max capacity"), health)
			c.capacity(number(strings.TrimSuffix(health, "%")), 100, lang)
		} else {
			value := func(key string) float64 {
				m := regexp.MustCompile("\"" + key + "\"\\s*=\\s*([0-9]+)").FindStringSubmatch(raw)
				if len(m) > 1 {
					return number(m[1])
				}
				return 0
			}
			c.capacity(value("AppleRawMaxCapacity"), value("DesignCapacity"), lang)
		}
		r.Cards = append(r.Cards, c)
	}
	disks := regexp.MustCompile("(?m)^/dev/disk[0-9]+").FindAllString(command("diskutil", "list", "physical"), -1)
	for _, p := range disks {
		text := command("diskutil", "info", p)
		c := Card{Title: tr(lang, "Диск", "Диск", "Drive") + " · " + filepath.Base(p)}
		c.add(tr(lang, "Модель", "Модель", "Model"), field(text, "Device / Media Name"))
		c.add(tr(lang, "Обсяг", "Объём", "Size"), field(text, "Disk Size"))
		c.add(tr(lang, "Інтерфейс", "Интерфейс", "Protocol"), field(text, "Protocol"))
		status := field(text, "SMART Status")
		c.add("SMART macOS", status)
		c.Warning = strings.Contains(status, "Fail")
		if r.Smartctl {
			c.smart(p, lang)
		}
		r.Cards = append(r.Cards, c)
	}
	sec := Card{Title: tr(lang, "Система й захист", "Система и защита", "System & security")}
	sec.add("FileVault", command("fdesetup", "status"))
	sec.add("SIP", command("csrutil", "status"))
	enrollment := command("profiles", "status", "-type", "enrollment")
	sec.add("MDM", field(enrollment, "MDM enrollment"))
	sec.add("DEP", field(enrollment, "Enrolled via DEP"))
	sec.Warning = strings.Contains(enrollment, "MDM enrollment: Yes") || strings.Contains(enrollment, "Enrolled via DEP: Yes")
	r.Cards = append(r.Cards, sec)
}
func scan(lang string) Report {
	lang = normLang(lang)
	_, err := exec.LookPath("smartctl")
	report := Report{Platform: "Linux", Smartctl: err == nil}
	if runtime.GOOS == "darwin" {
		mac(&report, lang)
	} else {
		linux(&report, lang)
	}
	if report.Device == "" {
		report.Device = report.Platform + " · " + runtime.GOARCH
	}
	if report.Profile == "" {
		report.Profile = tr(lang, "Загальна перевірка", "Общая проверка", "General check")
	}
	return report
}
func main() {
	os.Setenv("PATH", "/usr/bin:/bin:/usr/sbin:/sbin:/opt/homebrew/bin:/usr/local/bin")
	if len(os.Args) > 1 && os.Args[1] == "--json" {
		lang := "uk"
		if len(os.Args) > 2 {
			lang = os.Args[2]
		}
		json.NewEncoder(os.Stdout).Encode(scan(lang))
		return
	}
	listener, err := net.Listen("tcp4", "127.0.0.1:0")
	if err != nil {
		panic(err)
	}
	token := rand.Text()
	host := listener.Addr().String()
	url := "http://" + host + "/" + token + "/"
	var last atomic.Int64
	last.Store(time.Now().Unix())
	var busy atomic.Bool
	server := http.Server{ReadHeaderTimeout: 5 * time.Second}
	server.Handler = http.HandlerFunc(func(w http.ResponseWriter, q *http.Request) {
		prefix := "/" + token + "/"
		if q.Host != host || q.Method != "GET" || !strings.HasPrefix(q.URL.Path, prefix) {
			http.NotFound(w, q)
			return
		}
		last.Store(time.Now().Unix())
		w.Header().Set("Cache-Control", "no-store")
		w.Header().Set("Referrer-Policy", "no-referrer")
		w.Header().Set("X-Frame-Options", "DENY")
		switch strings.TrimPrefix(q.URL.Path, prefix) {
		case "":
			w.Header().Set("Content-Type", "text/html; charset=utf-8")
			w.Write(page)
		case "scan":
			if !busy.CompareAndSwap(false, true) {
				http.Error(w, "busy", 409)
				return
			}
			defer busy.Store(false)
			w.Header().Set("Content-Type", "application/json")
			json.NewEncoder(w).Encode(scan(q.URL.Query().Get("lang")))
		case "ping":
			w.WriteHeader(204)
		default:
			http.NotFound(w, q)
		}
	})
	go func() {
		for range time.Tick(15 * time.Second) {
			if !busy.Load() && time.Now().Unix()-last.Load() > 180 {
				server.Close()
				return
			}
		}
	}()
	fmt.Println("CheckState", url)
	opener := "xdg-open"
	if runtime.GOOS == "darwin" {
		opener = "open"
	}
	go exec.Command(opener, url).Run()
	server.Serve(listener)
}
