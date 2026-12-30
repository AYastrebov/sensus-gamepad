/* SPDX-License-Identifier: MIT
 * Gamepad: brings the driver gamepad.dll for games to use, and shows what the pad says. All of it goes through client/, as in a game. */
#include "tile.h"
#include "log.h"
#include "../client/ihupad.h"

static int set_up;
static int had = -1;
static PadState last;

/* the page's `status`: 0 no pad, 1 a pad, 2 the driver is missing, 3 the unit refused it, 4 it was stopped after three bad tries */
static void show(int status)
{
  if (status == had) return;
  had = status;
  ihu_log(L"[pad] status %d", status);
  tile_set("status", status);
}
static void open_it(void)
{
  set_up = pad_open(tile_base());
  ihu_log(L"[pad] set up: %d, error %u", set_up, set_up == PAD_REFUSED ? pad_error() : 0);
  tile_set("error", set_up == PAD_REFUSED ? (int)pad_error() : 0);
}
void gamepad_again(void) { pad_forgive(tile_base()); open_it(); }     /* the person's tap */
void on_start(void) { open_it(); }
void on_beat(void)
{
  PadState s;
  int in = pad_read(&s);
  show(in ? 1 : set_up == PAD_SET_UP ? 0 : set_up == PAD_NOT_INSTALLED ? 2 : set_up == PAD_STOPPED ? 4 : 3);
  if (s.buttons != last.buttons) { ihu_log(L"[pad] buttons %x", s.buttons); tile_set("buttons", (int)s.buttons); }
#define AXIS(a) if (s.a != last.a) tile_set(#a, s.a);
  AXIS(lt) AXIS(rt) AXIS(lx) AXIS(ly) AXIS(rx) AXIS(ry)
  last = s;
}
