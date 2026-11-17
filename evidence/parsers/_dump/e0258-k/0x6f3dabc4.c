
void FUN_6f3daaa0(int param_1,int param_2)

{
  int *piVar1;
  int iVar2;
  int *piVar3;
  int *in_ECX;
  undefined4 *puVar4;
  undefined4 uVar5;
  undefined4 *puVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined4 local_20;
  undefined4 local_1c;
  undefined4 local_18;
  undefined4 local_14;
  undefined4 local_10;
  undefined4 local_c;
  int local_8;
  
  piVar1 = (int *)in_ECX[0xc];
  if (piVar1 == (int *)0x0) {
    piVar1 = (int *)FUN_6f038ae0();
  }
  local_8 = 0;
  if ((((param_1 == 0) || ((in_ECX[8] & 0x100U) != 0)) || (in_ECX[0x71] == 0)) &&
     (((param_2 == 0 || ((in_ECX[8] & 0x100U) == 0)) || (in_ECX[0x71] == 0)))) {
    local_8 = 1;
  }
  else {
    uVar8 = 1;
    uVar7 = 1;
    uVar5 = 0;
    (**(code **)(*piVar1 + 0xec))(0,1,1);
    uVar5 = FUN_6f673200(uVar5);
    FUN_6f662bf0(uVar5,uVar7,uVar8);
  }
  if (((param_1 == 0) || (iVar2 = (**(code **)(*in_ECX + 0x308))(), iVar2 == 0)) ||
     (piVar3 = (int *)FUN_6f3f7c00(piVar1,&DAT_6fbe7274,0), piVar3 == (int *)0x0)) {
    if (param_2 == 0) {
      return;
    }
    iVar2 = (**(code **)(*in_ECX + 0x30c))();
    if (iVar2 == 0) {
      return;
    }
    piVar3 = (int *)FUN_6f3f7c60(piVar1,&DAT_6fbe7274,0,0);
    if (piVar3 == (int *)0x0) {
      return;
    }
  }
  if (local_8 != 0) {
    FUN_6f655ee0();
  }
  puVar6 = &local_20;
  (**(code **)(*piVar3 + 0xb8))(puVar6);
  FUN_6f03b720(puVar6);
  local_14 = local_20;
  local_10 = local_1c;
  uVar8 = 0;
  local_c = local_18;
  puVar6 = &local_10;
  uVar7 = 0;
  puVar4 = &local_14;
  uVar5 = 0;
  (**(code **)(*piVar1 + 0xec))(0,piVar3,puVar4,puVar6,0,0);
  uVar5 = FUN_6f67e640(uVar5,piVar3,puVar4,puVar6,uVar7,uVar8);
  FUN_6f675d60(uVar5);
  return;
}

