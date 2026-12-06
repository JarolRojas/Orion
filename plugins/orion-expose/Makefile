# Else exist specifically for clang
ifeq ($(CXX),g++)
    EXTRA_FLAGS = --no-gnu-unique
else
    EXTRA_FLAGS =
endif

CXXFLAGS ?= -O2
CXXFLAGS += -shared -fPIC -std=c++2b -Wall -Wextra -Wpedantic
INCLUDES = `pkg-config --cflags pixman-1 libdrm hyprland libinput libudev wayland-server xkbcommon cairo librsvg-2.0 gdk-pixbuf-2.0 gio-unix-2.0 | sed 's/-I/-isystem /g'`
LIBS = `pkg-config --libs cairo librsvg-2.0 gdk-pixbuf-2.0 gio-unix-2.0`

SRC = main.cpp layout.cpp expose.cpp ui.cpp icons.cpp
TARGET = orion-expose.so

all: $(TARGET)

$(TARGET): $(SRC)
	$(CXX) $(CXXFLAGS) $(LDFLAGS) $(EXTRA_FLAGS) $(INCLUDES) $^ -o $@ $(LIBS)

clean:
	rm -f ./$(TARGET)

.PHONY: all clean
