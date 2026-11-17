
void FUN_6f41a090(void)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  int iVar5;
  int *in_ECX;
  bool bVar6;
  undefined4 uVar7;
  
  piVar1 = (int *)FUN_6f3fa6b0();
  if (((in_ECX[8] & 0x100U) != 0) && (in_ECX[0x66] <= in_ECX[0x71])) {
    if (piVar1 == (int *)0x0) {
      return;
    }
    (**(code **)(*in_ECX + 0x340))(piVar1,1);
    return;
  }
  iVar2 = FUN_6f3e1ec0(piVar1,0,1);
  if (iVar2 != 0) {
    return;
  }
  iVar2 = in_ECX[0xc];
  if (iVar2 == 0) {
    iVar2 = FUN_6f038ae0();
  }
  uVar3 = (**(code **)(*piVar1 + 0xb8))();
  uVar7 = 1;
  uVar4 = FUN_6f3fa330(&stack0x00000004,in_ECX[0x14]);
  iVar5 = FUN_6f03e3a0(uVar4,uVar3,uVar7);
  if ((iVar5 == 0) && (iVar5 = FUN_6f03bad0(0), iVar5 == 0)) {
    iVar5 = in_ECX[0x67];
    bVar6 = false;
    if (iVar5 != 0) goto LAB_6f41a18c;
    FUN_6f673b30();
    FUN_6f674c50(0xd0167,500);
    *(uint *)(iVar2 + 0x5c) = *(uint *)(iVar2 + 0x5c) | 2;
  }
  else {
    if ((in_ECX[8] & 0x1000U) != 0) {
      in_ECX[8] = in_ECX[8] | 0x40000000;
      FUN_6f418cc0(piVar1);
      return;
    }
    in_ECX[0x67] = 3;
  }
  iVar5 = in_ECX[0x67];
  bVar6 = iVar5 == 0;
LAB_6f41a18c:
  if (bVar6 || iVar5 < 0) {
    FUN_6f3d9100(piVar1);
    return;
  }
  uVar4 = 0;
  uVar3 = FUN_6f3fa330(&stack0x00000004,in_ECX[0x14]);
  FUN_6f674f80(0xd0171,piVar1,uVar3,uVar4);
  if (in_ECX[0x67] == 3) {
    FUN_6f6747f0(0xd0151);
  }
  else {
    FUN_6f674c50(0xd0167,500);
  }
  FUN_6f675070(5);
  *(uint *)(iVar2 + 0x5c) = *(uint *)(iVar2 + 0x5c) | 2;
  FUN_6f3d81f0();
  in_ECX[0x67] = in_ECX[0x67] + -1;
  return;
}

