
void FUN_6f3eeec0(undefined4 param_1,int param_2)

{
  int *piVar1;
  undefined4 uVar2;
  undefined4 uVar3;
  int iVar4;
  uint uVar5;
  int *in_ECX;
  bool bVar6;
  int local_18;
  undefined4 local_14;
  int local_10;
  int *local_c;
  int local_8;
  
  piVar1 = (int *)in_ECX[0xc];
  if (piVar1 == (int *)0x0) {
    local_c = piVar1;
    piVar1 = (int *)FUN_6f038ae0();
  }
  local_c = piVar1;
  uVar2 = (**(code **)(*piVar1 + 0xec))();
  local_14 = FUN_6f668890();
  iVar4 = *in_ECX;
  local_18 = in_ECX[0x29];
  if (param_2 == 0) {
    uVar3 = (**(code **)(*piVar1 + 0xec))(param_1);
    iVar4 = (**(code **)(iVar4 + 0x300))(uVar3);
  }
  else {
    uVar3 = (**(code **)(*piVar1 + 0xec))(param_2);
    iVar4 = (**(code **)(iVar4 + 0x348))(uVar3);
  }
  if ((iVar4 == 0) &&
     (((local_18 != 0 || (iVar4 = FUN_6f66ec30(), iVar4 == 0)) ||
      (iVar4 = (**(code **)(*in_ECX + 0x310))(local_14,param_1), iVar4 != 0)))) {
    local_10 = 0;
    if (param_2 == 0) {
      FUN_6f3dc150(param_1,&local_8,&local_18,&local_10);
    }
    else {
      FUN_6f3dc270(param_2,&local_8,&local_18);
    }
    FUN_6f23db10(-local_8,0,0,0);
    FUN_6f23db50(-local_18,0,0,0);
    bVar6 = local_10 != 0;
    iVar4 = FUN_6f039860();
    FUN_6f039900(iVar4 - (uint)bVar6);
    local_8 = 0;
    if (param_2 == 0) {
      iVar4 = FUN_6f6ace60();
      piVar1 = local_c;
      if (iVar4 != 0) {
        (**(code **)(*local_c + 0xec))();
        local_8 = FUN_6f6ac3c0();
        local_8 = local_8 + 1;
      }
    }
    else {
      uVar3 = FUN_6f247c70(param_2);
      local_8 = FUN_6f247c50(uVar3);
      FUN_6f24bec0(param_2);
      piVar1 = local_c;
    }
    iVar4 = (**(code **)(*in_ECX + 0x324))();
    if (iVar4 == 0) {
      FUN_6f3ef110();
      FUN_6f3da830(param_1,param_2,local_8,0,local_10);
      uVar5 = (uint)*(ushort *)(DAT_6fbe4238 + 0x28);
      uVar3 = (**(code **)(*piVar1 + 100))(uVar5);
      uVar3 = FUN_6f1cce70(uVar3,uVar5);
      FUN_6f4184a0(uVar3);
      FUN_6f358540(param_2,local_8,0,uVar2);
      FUN_6f3e4860();
      return;
    }
    iVar4 = 1;
    if (1 < in_ECX[0x28]) {
      piVar1 = in_ECX + 0x2a;
      while (*piVar1 != 0) {
        iVar4 = iVar4 + 1;
        piVar1 = piVar1 + 1;
        if (in_ECX[0x28] <= iVar4) {
          return;
        }
      }
      FUN_6f3da830(param_1,param_2,local_8,iVar4,local_10);
      FUN_6f358540(param_2,local_8,iVar4,uVar2);
    }
  }
  return;
}

