
void FUN_6f58b840(int param_1)

{
  int *piVar1;
  undefined4 uVar2;
  int iVar3;
  int iVar4;
  int *in_ECX;
  bool bVar5;
  int local_18;
  int local_14;
  int *local_10;
  int local_c;
  undefined4 local_8;
  
  piVar1 = (int *)in_ECX[0xc];
  if (piVar1 == (int *)0x0) {
    local_10 = piVar1;
    piVar1 = (int *)FUN_6f038ae0();
  }
  local_10 = piVar1;
  uVar2 = (**(code **)(*piVar1 + 0xec))();
  local_8 = FUN_6f1c3330(uVar2);
  iVar3 = *in_ECX;
  uVar2 = (**(code **)(*piVar1 + 0xec))(param_1);
  iVar3 = (**(code **)(iVar3 + 0x300))(uVar2);
  if (iVar3 == 0) {
    iVar3 = in_ECX[0x28];
    if ((iVar3 == 0) && (iVar4 = (**(code **)(*in_ECX + 0x310))(local_8,param_1), iVar4 == 0)) {
      return;
    }
    FUN_6f568350(param_1,&local_14,&local_18,&local_c);
    FUN_6f23db10(-local_14,0,0,0);
    FUN_6f23db50(-local_18,0,0,0);
    bVar5 = local_c != 0;
    iVar4 = FUN_6f039860();
    FUN_6f039900(iVar4 - (uint)bVar5);
    if (iVar3 == 0) {
      iVar3 = FUN_6f46f440(0x416d6963,0,0,1,1);
      if (iVar3 != 0) {
        FUN_6f3ee3c0(0,1);
      }
      FUN_6f46f2d0(0);
      FUN_6f3ee3c0(0,1);
      FUN_6f46f180(0,1,0,0);
      in_ECX[0x28] = param_1;
      in_ECX[0x2f] = in_ECX[0x2f] | (uint)(local_c != 0);
      FUN_6f24d520(param_1,0);
      iVar3 = *in_ECX;
      uVar2 = FUN_6f66e6e0();
      (**(code **)(iVar3 + 0x348))(uVar2);
      (**(code **)(*in_ECX + 0x334))(param_1,0,0);
      FUN_6f3e4860();
      return;
    }
    iVar3 = 1;
    if (1 < in_ECX[0x27]) {
      piVar1 = in_ECX + 0x29;
      while (*piVar1 != 0) {
        iVar3 = iVar3 + 1;
        piVar1 = piVar1 + 1;
        if (in_ECX[0x27] <= iVar3) {
          return;
        }
      }
      in_ECX[iVar3 + 0x28] = param_1;
      in_ECX[0x2f] = in_ECX[0x2f] | (uint)(local_c != 0) << ((byte)iVar3 & 0x1f);
      FUN_6f24d520(param_1,0);
      (**(code **)(*in_ECX + 0x334))(param_1,iVar3,0);
    }
  }
  return;
}

