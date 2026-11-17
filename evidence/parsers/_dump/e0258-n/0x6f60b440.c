
void FUN_6f60b440(void)

{
  int iVar1;
  undefined4 uVar2;
  int iVar3;
  int iVar4;
  int *piVar5;
  undefined4 uVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  
  iVar1 = FUN_6f46f440(0x41687272,1,0,1,1);
  uVar9 = 1;
  uVar8 = 1;
  uVar7 = 0;
  uVar6 = 0;
  uVar2 = FUN_6f3f8270(0,0,1,1);
  iVar3 = FUN_6f46f440(uVar2,uVar6,uVar7,uVar8,uVar9);
  iVar4 = FUN_6f46f440(0x426d696c,0,0,1,1);
  if (iVar4 == 0) {
    if (iVar1 != 0) {
      FUN_6f3eda10(1);
    }
    piVar5 = (int *)FUN_6f5f4a20();
    (**(code **)(*piVar5 + 0x358))();
    FUN_6f46e090(piVar5);
  }
  else {
    *(uint *)(iVar4 + 0x20) = *(uint *)(iVar4 + 0x20) | 0x100;
    FUN_6f471160(iVar4);
    if (iVar1 != 0) {
      FUN_6f40f160(1);
    }
    if (iVar3 != 0) {
      FUN_6f40f1e0(1);
      return;
    }
  }
  return;
}

