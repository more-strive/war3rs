
void FUN_6f41ab80(int param_1)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  undefined4 uVar5;
  int in_ECX;
  
  piVar1 = *(int **)(in_ECX + 0x30);
  if (piVar1 == (int *)0x0) {
    piVar1 = (int *)FUN_6f038ae0();
  }
  if ((((*(uint *)(in_ECX + 0x20) & 0x8000) != 0) && (iVar2 = FUN_6f3fa8a0(), iVar2 != 0)) &&
     (param_1 = FUN_6f46f440(0x41676c64,0,0,1,1), param_1 != 0)) {
    iVar2 = *(int *)(param_1 + 0x6c);
    iVar3 = FUN_6f02a380(0);
    (**(code **)(*piVar1 + 0xec))();
    iVar4 = FUN_6f8a1480();
    uVar5 = 1;
    if (iVar4 == 0) {
      uVar5 = *(undefined4 *)(in_ECX + 0x194);
    }
    iVar4 = FUN_6f5c8d80(uVar5);
    FUN_6f3ddd60(iVar4,0);
    if ((iVar4 != 0) && (iVar4 = FUN_6f1ccf10(piVar1), iVar4 != 0)) {
      iVar4 = *(int *)(param_1 + 0x6c);
      if (iVar4 < 1) {
        FUN_6f668e40();
      }
      else {
        if (iVar2 <= iVar3) {
          return;
        }
        iVar2 = FUN_6f02a380(0);
        if (iVar2 < iVar4) {
          return;
        }
        FUN_6f668e40();
      }
      FUN_6f3589a0();
      FUN_6f02a260("PingAdvisorColor",0);
      FUN_6f35a010(&param_1,1,0);
    }
  }
  return;
}

