package main

import (
	"strings"
	"testing"
)

func TestScan(t *testing.T) {
	c := Card{}
	c.capacity(7200, 10000, "en")
	if !c.Warning || !strings.Contains(c.Lines[0], "28.0%") {
		t.Fatal(c)
	}
	if field("  Cycle Count: 870\n  Condition: Normal", "Cycle Count") != "870" {
		t.Fail()
	}
	if !strings.Contains(string(page), "https://www.smartmontools.org/#downloads") {
		t.Fail()
	}
	for _, lang := range []string{"uk", "ru", "en"} {
		var m Report
		mac(&m, lang)
		if len(m.Cards) < 2 {
			t.Fatal(m)
		}
		var l Report
		linux(&l, lang)
		if len(l.Cards) < 2 {
			t.Fatal(l)
		}
	}
}
