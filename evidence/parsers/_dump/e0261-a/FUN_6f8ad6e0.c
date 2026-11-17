
void FUN_6f8ad6e0(undefined4 *param_1,int param_2,int *param_3,float *param_4,float *param_5)

{
  undefined4 uVar1;
  int iVar2;
  int *piVar3;
  int *in_ECX;
  undefined4 uVar4;
  undefined4 uVar5;
  int local_2c;
  int iStack_28;
  undefined4 local_24;
  undefined8 local_20;
  undefined4 local_18;
  int local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f942768;
  local_10 = ExceptionList;
  if ((*(byte *)(param_1 + 8) & 1) != 0) {
    return;
  }
  ExceptionList = &local_10;
  if ((param_1[0x68] & param_1[0x67]) == 0xffffffff) {
    uVar1 = 0;
  }
  else {
    uVar1 = FUN_6f044150(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  }
  FUN_6f1fdc00(uVar1);
  local_8 = 0;
  if (param_1 == (undefined4 *)0x0) {
    local_14 = -1;
  }
  else {
    local_14 = param_1[9];
    if (local_14 == 0xd004b) goto LAB_6f8ad969;
  }
  local_20 = CONCAT44(*param_5,*param_4);
  local_18 = DAT_6fbb81d4;
  if ((((param_3 == in_ECX) && ((param_2 == 0xd0012 || (param_2 == 0xd0014)))) &&
      (((param_1[0x17] & 0x20000000) == 0 || (0 < (int)param_1[0x80])))) &&
     (iVar2 = FUN_6f8adb80(0,param_1), iVar2 == 0)) {
    iVar2 = FUN_6f8adb80(param_1,0);
    if (iVar2 == 0) {
      param_3 = (int *)FUN_6f89b4c0();
      if (((param_3 == (int *)0x0) || (iVar2 = FUN_6f8adb80(param_1,param_3), iVar2 == 0)) &&
         ((param_3 = (int *)FUN_6f8a7200(), param_3 == (int *)0x0 ||
          (iVar2 = FUN_6f8adb80(param_1,param_3), iVar2 == 0)))) {
        iVar2 = FUN_6f5ea240();
        if (iVar2 != 0) {
          uVar5 = 1;
          uVar4 = 1;
          uVar1 = FUN_6f67e640(0,iVar2,&DAT_6fbb81d4,&DAT_6fbb81d4,0,0);
          FUN_6f662bf0(uVar1,uVar4,uVar5);
          goto LAB_6f8ad969;
        }
        iVar2 = *in_ECX;
      }
      else {
        iVar2 = *param_3;
      }
      piVar3 = &local_2c;
      (**(code **)(iVar2 + 0xb8))(piVar3);
      FUN_6f03b720(piVar3);
      local_20 = CONCAT44(iStack_28,local_2c);
      local_18 = local_24;
    }
    else {
      iStack_28 = in_ECX[0x18];
      local_2c = in_ECX[0x16];
      local_20 = CONCAT44(iStack_28,local_2c);
      local_18 = DAT_6fbb81d4;
    }
    param_3 = (int *)0x0;
  }
  if (((param_1[0x65] == 3) || (local_14 == 0xd0003)) || (local_14 == 0xd0011)) {
    FUN_6f656750();
    uVar1 = FUN_6f67e640(0,param_3,&local_20,(int)&local_20 + 4,0,0);
    FUN_6f675d60(uVar1);
  }
  else if ((local_14 != param_2) ||
          ((piVar3 = (int *)FUN_6f6690e0(), piVar3 != param_3 &&
           (((param_3 != (int *)0x0 || (iVar2 = FUN_6f6690e0(), iVar2 != 0)) ||
            (((float)param_1[0x12] != *param_4 || ((float)param_1[0x14] != *param_5)))))))) {
    uVar5 = 1;
    uVar4 = 1;
    uVar1 = FUN_6f67e640(0,param_3,&local_20,(int)&local_20 + 4,0,0);
    FUN_6f662bf0(uVar1,uVar4,uVar5);
  }
LAB_6f8ad969:
  local_8 = 0xffffffff;
  if (param_1 != (undefined4 *)0x0) {
    piVar3 = param_1 + 1;
    *piVar3 = *piVar3 + -1;
    if (*piVar3 == 0) {
      (**(code **)*param_1)();
    }
  }
  ExceptionList = local_10;
  return;
}

