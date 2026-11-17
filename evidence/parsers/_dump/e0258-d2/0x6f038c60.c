
void FUN_6f038c60(uint param_1)

{
  int *piVar1;
  uint uVar2;
  int *in_ECX;
  undefined4 *puVar3;
  uint uVar4;
  undefined4 local_28;
  undefined4 local_24;
  int *local_20;
  uint local_1c;
  uint local_18;
  undefined4 *local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  uVar2 = param_1;
  puStack_c = &LAB_6f8affe0;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  puVar3 = (undefined4 *)0x0;
  local_14 = (undefined4 *)0x0;
  local_8 = 1;
  local_20 = in_ECX;
  (**(code **)(*in_ECX + 0x4c))(param_1,DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  FUN_6f04d4f0(&local_1c);
  local_18 = 0;
  if (local_1c != 0) {
    do {
      FUN_6f04d4f0(&local_28);
      FUN_6f04d4f0(&param_1);
      uVar4 = 0;
      if (param_1 != 0) {
        do {
          FUN_6f037be0();
          FUN_6f04d4f0(&local_24);
          puVar3 = local_14;
          if (local_14 != (undefined4 *)0x0) {
            FUN_6f039070(local_28,local_24,local_14);
          }
          uVar4 = uVar4 + 1;
        } while (uVar4 < param_1);
      }
      local_18 = local_18 + 1;
      in_ECX = local_20;
    } while (local_18 < local_1c);
  }
  (**(code **)(*in_ECX + 0x54))(uVar2,0x40190064,0x400);
  (**(code **)(*in_ECX + 0x54))(uVar2,0x40190065,0x400);
  (**(code **)(*in_ECX + 0x54))(uVar2,0x40190066,0x400);
  (**(code **)(*in_ECX + 0x54))(uVar2,0x40190067,0x400);
  (**(code **)(*in_ECX + 0x54))(uVar2,0x40190068,0x400);
  local_8 = 0xffffffff;
  if (puVar3 != (undefined4 *)0x0) {
    piVar1 = puVar3 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*puVar3)();
    }
  }
  ExceptionList = local_10;
  return;
}

