
undefined4
FUN_6f21d0a0(undefined4 param_1,undefined4 param_2,undefined4 *param_3,undefined4 *param_4)

{
  int *piVar1;
  undefined4 uVar2;
  undefined4 local_48;
  int local_44;
  undefined4 local_40;
  undefined4 *local_3c;
  undefined4 local_38;
  undefined4 local_34;
  undefined4 local_30;
  undefined4 local_2c;
  undefined4 local_28;
  undefined4 local_24;
  undefined4 local_20;
  undefined4 *local_1c;
  undefined4 local_18;
  undefined4 *local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8c42b8;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  local_14 = (undefined4 *)
             Ordinal_401(0x10,
                         "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\Game/CGroup.cpp"
                         ,0x1b7,0,DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  if (local_14 == (undefined4 *)0x0) {
    local_14 = (undefined4 *)0x0;
  }
  else {
    local_14[1] = 0;
    local_14[2] = 0xffffffff;
    local_14[3] = 0xffffffff;
    *local_14 = CMoveReq::vftable;
  }
  if (local_14 != (undefined4 *)0x0) {
    local_14[1] = local_14[1] + 1;
  }
  local_8 = 0;
  local_1c = local_14;
  FUN_6f7732d0();
  FUN_6f773630(*param_3,*param_4,0);
  FUN_6f34f3a0();
  local_44 = FUN_6f399290(param_1);
  local_38 = 0;
  if (local_44 == 0) {
    local_44 = 4;
  }
  local_34 = 0;
  local_24 = *param_4;
  local_3c = local_14;
  local_28 = *param_3;
  local_2c = param_2;
  local_30 = 0;
  local_20 = 0;
  local_40 = local_18;
  local_48 = param_1;
  FUN_6f2110e0(FUN_6f216170,0xc,&local_48);
  FUN_6f2110e0(FUN_6f216530,0xc,&local_48);
  uVar2 = local_20;
  local_8 = 0xffffffff;
  if (local_14 != (undefined4 *)0x0) {
    piVar1 = local_14 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_14)();
    }
  }
  ExceptionList = local_10;
  return uVar2;
}

