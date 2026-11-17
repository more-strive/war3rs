
void FUN_6f3fbdf0(int *param_1,int param_2)

{
  int *piVar1;
  int iVar2;
  uint uVar3;
  int iVar4;
  undefined4 uVar5;
  int *in_ECX;
  int *piVar6;
  undefined4 uVar7;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8e8710;
  local_10 = ExceptionList;
  uVar3 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  if ((in_ECX[8] & 0x40000000U) == 0) {
    in_ECX[0x6f] = -1;
    in_ECX[0x6e] = -1;
  }
  FUN_6f3d81f0(uVar3);
  piVar1 = param_1;
  local_8 = 0;
  piVar6 = (int *)0x0;
  if (param_1 != (int *)0x0) {
    FUN_6f6a4440();
    (**(code **)(*piVar1 + 0x1c))();
    iVar4 = FUN_6f02fbf0();
    if (iVar4 != 0) {
      piVar1[1] = piVar1[1] + 1;
      piVar6 = piVar1;
    }
  }
  local_8 = 1;
  if ((piVar6 != (int *)0x0) && (in_ECX[0x71] == 0)) {
    (**(code **)(*in_ECX + 0x340))(piVar6,1);
  }
  in_ECX[0x67] = 0;
  iVar4 = in_ECX[0xc];
  if (iVar4 == 0) {
    iVar4 = FUN_6f038ae0();
  }
  FUN_6f675070(0);
  FUN_6f6747f0(0xd0166);
  FUN_6f6747f0(0xd0148);
  FUN_6f6747f0(0xd014a);
  FUN_6f6747f0(0xd0152);
  iVar2 = param_2;
  if (piVar6 == (int *)0x0) {
    FUN_6f674d50(0xd0161,0xd0032,param_2);
    param_1 = *(int **)(iVar2 + 0x14);
    param_2 = *(int *)(iVar2 + 0x10);
    FUN_6f6749f0(0xd016e,&param_2,&param_1,&DAT_6fbb81d4,0);
  }
  else {
    FUN_6f674f80(0xd0185,piVar6,&DAT_6fbb81d4,0);
    FUN_6f674f80(0xd0184,piVar6,&DAT_6fbb81d4,0);
    uVar7 = 0;
    uVar5 = FUN_6f3fa330(&param_1,in_ECX[0x14]);
    FUN_6f674f80(0xd0171,piVar6,uVar5,uVar7);
  }
  if (((in_ECX[8] & 0x40000000U) != 0) || ((*(byte *)(iVar4 + 0x5c) & 4) != 0)) {
    FUN_6f6747f0(0xd0150);
  }
  FUN_6f6747f0(0xd014c);
  FUN_6f6747f0(0xd014e);
  FUN_6f6747f0(0xd0178);
  FUN_6f675070(5);
  if (((*(byte *)(iVar4 + 0x5c) & 4) != 0) && (*(int *)(iVar4 + 0x30) == 0x7567686f)) {
    FUN_6f043700(&DAT_6fbe7284,0xd01c2,in_ECX,1,0);
  }
  local_8 = 0xffffffff;
  if (piVar6 != (int *)0x0) {
    piVar1 = piVar6 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*piVar6)();
    }
  }
  ExceptionList = local_10;
  return;
}

