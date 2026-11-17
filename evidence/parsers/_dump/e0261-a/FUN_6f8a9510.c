
void FUN_6f8a9510(int *param_1,undefined4 param_2,undefined4 *param_3)

{
  int *piVar1;
  int iVar2;
  undefined4 *puVar3;
  undefined4 uVar4;
  int in_ECX;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined4 uVar7;
  undefined4 local_20;
  undefined4 local_1c;
  undefined4 local_18;
  undefined4 local_14;
  undefined4 local_10;
  undefined4 local_c;
  undefined4 local_8;
  
  piVar1 = param_1;
  if (param_1 == (int *)0x0) {
    param_3 = *(undefined4 **)(in_ECX + 0xdc);
    param_1 = *(int **)(in_ECX + 0xd4);
    FUN_6f8a93e0(&param_1,&param_3,0,&DAT_6fbf190c,1);
    return;
  }
  if ((*(byte *)(in_ECX + 0x6c) & 0x20) != 0) {
    iVar2 = FUN_6f66ea60(1);
    puVar3 = &DAT_6fbf1908;
    if (iVar2 != 0) goto LAB_6f8a956b;
  }
  puVar3 = param_3;
LAB_6f8a956b:
  local_8 = *puVar3;
  param_1 = piVar1 + 0x59;
  iVar2 = FUN_6f03e3a0(&local_8,param_1,1);
  puVar3 = &local_20;
  (**(code **)(*piVar1 + 0xb8))(puVar3);
  FUN_6f03b720(puVar3);
  puVar3 = param_3;
  local_10 = local_1c;
  local_c = local_18;
  local_14 = local_20;
  FUN_6f8a93e0(&local_14,&local_10,param_2,param_3,iVar2 == 0);
  if (iVar2 != 0) {
    uVar7 = 0;
    uVar6 = 1;
    uVar5 = 1;
    uVar4 = FUN_6f8a9b30(&param_3);
    FUN_6f03d3e0(param_1,puVar3,0xd0198,in_ECX,uVar4,uVar5,uVar6,uVar7);
  }
  return;
}

