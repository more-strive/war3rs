
undefined4 * FUN_6f6b1500(undefined4 *param_1,int *param_2,undefined4 *param_3)

{
  int *piVar1;
  int *piVar2;
  uint uVar3;
  int iVar4;
  int iVar5;
  undefined1 local_38 [16];
  undefined4 local_28;
  int local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f92f4b8;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  FUN_6f6856d0(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  piVar1 = param_2;
  FUN_6f6b6e70(local_38,param_2,param_3);
  uVar3 = *(uint *)(local_14 + 0x20);
  if (((((uVar3 & 0x20000000) == 0) && ((uVar3 & 0x10000000) == 0)) && ((uVar3 & 2) != 0)) &&
     (piVar1 != (int *)0x0)) {
    iVar4 = (**(code **)(*piVar1 + 0x1c))();
    iVar5 = FUN_6f667470();
    if (iVar4 == iVar5) {
      FUN_6f1b9690(piVar1);
      local_8 = 0;
      if ((*(uint *)(local_14 + 0x30) & *(uint *)(local_14 + 0x2c)) != 0xffffffff) {
        iVar4 = FUN_6f044150();
        if (iVar4 != 0) {
          iVar4 = FUN_6f6526a0(iVar4,0,4);
          if (iVar4 != 0) {
            iVar4 = FUN_6f46f0d0(local_38);
            if (iVar4 != 0) {
              local_8 = 0xffffffff;
              *param_1 = DAT_6fbb81d4;
              if (param_3 != (undefined4 *)0x0) {
                piVar1 = param_3 + 1;
                *piVar1 = *piVar1 + -1;
                if (*piVar1 == 0) {
                  (**(code **)*param_3)();
                }
              }
              ExceptionList = local_10;
              return param_1;
            }
          }
        }
      }
      local_8 = 0xffffffff;
      if (param_3 != (undefined4 *)0x0) {
        piVar2 = param_3 + 1;
        *piVar2 = *piVar2 + -1;
        if (*piVar2 == 0) {
          (**(code **)*param_3)();
        }
      }
    }
  }
  (**(code **)(*piVar1 + 0x120))(&param_2,local_38,*(uint *)(local_14 + 0x20) >> 1 & 1,0);
  *param_1 = local_28;
  ExceptionList = local_10;
  return param_1;
}

