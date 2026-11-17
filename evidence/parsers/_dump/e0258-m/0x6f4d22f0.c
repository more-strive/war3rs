
void FUN_6f4d22f0(void)

{
  bool bVar1;
  int *piVar2;
  int iVar3;
  int *piVar4;
  int iVar5;
  int *in_ECX;
  int iVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  int local_10;
  int local_c;
  int local_8;
  
  piVar2 = (int *)in_ECX[0xc];
  if (piVar2 == (int *)0x0) {
    piVar2 = (int *)FUN_6f038ae0();
  }
  iVar3 = (**(code **)(*piVar2 + 0xec))();
  if ((iVar3 != 0xf) && (iVar3 != 0xd)) {
    local_8 = in_ECX[0x24];
    piVar4 = (int *)in_ECX[0xc];
    if (piVar4 == (int *)0x0) {
      piVar4 = (int *)FUN_6f038ae0();
    }
    (**(code **)(*piVar4 + 0xec))();
    iVar3 = FUN_6f8a1480();
    if (iVar3 != 0) {
      local_8 = 1;
    }
    iVar3 = FUN_6f1ccf10(piVar2);
    local_10 = in_ECX[0x1b];
    local_c = iVar3;
    if (local_8 < local_10) {
      iVar3 = FUN_6f02a380(0);
      bVar1 = iVar3 < local_10;
      in_ECX[0x1b] = in_ECX[0x1b] - local_8;
      FUN_6f4cbf00();
      iVar3 = local_c;
      if ((bVar1) && (local_c != 0)) {
        iVar6 = in_ECX[0x1b];
        iVar5 = FUN_6f02a380(0);
        if (iVar6 <= iVar5) {
          FUN_6f668e40();
          FUN_6f3589a0();
          FUN_6f02a260("PingAdvisorColor",0);
          FUN_6f35a010(&local_10,1,0);
        }
      }
    }
    else {
      in_ECX[0x1b] = 0;
      FUN_6f4a4380();
      if (iVar3 != 0) {
        FUN_6f668e40();
        FUN_6f3589a0();
        FUN_6f02a260("PingAdvisorColor",0);
        FUN_6f35a010(&local_10,1,0);
      }
      (**(code **)(*in_ECX + 0x2fc))();
    }
    if ((*(byte *)(piVar2 + 0x17) & 4) != 0) {
      (**(code **)(*piVar2 + 0xec))();
      FUN_6f89cd40();
    }
    uVar9 = 1;
    uVar8 = 1;
    uVar7 = 1;
    iVar6 = local_8;
    FUN_6f668890(local_8,1,1,1);
    local_8 = FUN_6f23db10(iVar6,uVar7,uVar8,uVar9);
    if ((0 < local_8) && (iVar3 != 0)) {
      FUN_6f3d8ae0(0,0);
    }
    thunk_FUN_6f359920();
  }
  return;
}

